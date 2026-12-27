//! The `releaseant` command line as a library function, so every part of it can be tested in
//! process and other binaries can wrap it. Dry-run is the default; uploading and yanking need
//! `--execute`. `src/main.rs` is a one-line call to [`run`].

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use clap::{Parser, Subcommand};

use crate::cargo::Cargo;
use crate::ci::{CiVerdict, GhProbe, choose_checks, slug_of, wait_checks, wait_green};
use crate::clock::{SystemClock, now_unix};
use crate::crates_io::{CratesIo, Index, index_url};
use crate::externals::missing_externals;
use crate::ledger::{Event, EventKind, Ledger, LedgerLock};
use crate::names::{CratesIoOwners, check_names, describe as describe_name};
use crate::pipeline::{
    CargoAddCheck, Exception, NameCheck, PipelineError, PublishArgs, Summary, check_metadata,
    describe_state, package_all, prepare, publish, readback,
};
use crate::preflight::{Problem, parse_require};
use crate::proc::{self, Tool};
use crate::registry::{Clock, Lookup, Registry};
use crate::retry::{Ended, RetryPolicy, until_visible};
use crate::run::{Mode, Options, Outcome};
use crate::tag::{
    TagOutcome, TagRequest, crate_tag, landed_crates, release_tag, release_version, tag_release,
};
use crate::verify::verify_set;
use crate::yank::{CargoYank, YankOutcome, yank};

#[derive(Parser)]
#[command(
    version,
    about = "Ordered, verified, resumable crates.io publishing with read-back"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Args, Clone)]
struct Source {
    /// The git repository to publish from.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// Full 40-hex commit SHA to publish (a branch name is refused).
    #[arg(long)]
    sha: String,
}

#[derive(clap::Args, Clone)]
struct MetadataPolicy {
    /// Treat these missing quality fields as errors instead of warnings (comma-separated; one or more
    /// of readme, keywords, rust-version, categories, repository, homepage, documentation). A missing description or licence,
    /// or a value crates.io refuses, is always an error.
    #[arg(long = "require-metadata", value_delimiter = ',')]
    require_metadata: Vec<String>,
}

impl MetadataPolicy {
    fn set(&self) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
        parse_require(&self.require_metadata).map_err(Into::into)
    }
}

/// Metadata problems that did not stop the run, on stderr so a plan on stdout stays clean.
/// Progress lines on stderr, each led by the time since the command started (`[03:12]`).
fn stderr_progress() -> crate::progress::ProgressSink {
    crate::progress::writer_sink(std::io::stderr())
}

fn print_warnings(warnings: &[Problem]) {
    for w in warnings {
        eprintln!("warning: {w}");
    }
}

// Parsed once per process; boxing `Publish`'s fields would only complicate the match below.
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
enum Command {
    /// Print the publish order for a commit.
    Plan {
        #[command(flatten)]
        source: Source,
        /// Also ask the index whether every dependency outside the set is satisfiable (needs network).
        #[arg(long)]
        check_externals: bool,
        /// Package the commit and take the dependency edges from the packaged manifests. Where they
        /// differ from the usual rule, print the difference, order by the packaged ones and exit 1.
        #[arg(long)]
        exact: bool,
        /// Refuse (exit 4) a crate whose `rust-version` is older than a dependency needs: no matching
        /// published version fits it, or a crate of the set declares a newer one. Notes (an older
        /// matching version fits) are printed and do not refuse (needs network).
        #[arg(long)]
        check_rust_version: bool,
        /// Show the plan without this crate, as `publish --exclude` would run it.
        #[arg(long = "exclude")]
        exclude: Vec<String>,
        /// Show only this crate, as `publish --only` would run it (repeatable).
        #[arg(long = "only", conflicts_with = "exclude")]
        only: Vec<String>,
        /// After each crate, say whether the registry already has that version (needs network).
        #[arg(long)]
        registry: bool,
        /// For every crate whose planned version is not on the registry, ask who owns the name if it
        /// exists (needs network). A name owned by none of ours (`--owner`, `[names] owners`) is exit 4,
        /// and so is a lookup that fails: the collision that crates.io otherwise reports at upload.
        #[arg(long)]
        check_names: bool,
        /// A crates.io login that counts as ours for `--check-names` (repeatable, or comma-separated);
        /// adds to `[names] owners` in `releaseant.toml`.
        #[arg(long, value_delimiter = ',', requires = "check_names")]
        owner: Vec<String>,
        #[command(flatten)]
        policy: MetadataPolicy,
    },
    /// Package the commit and build the extracted tarballs; uploads nothing.
    Verify {
        #[command(flatten)]
        source: Source,
        /// Build only this crate (repeatable). The others are still packaged and patched in, so a
        /// dependency of the set resolves to the commit's own copy.
        #[arg(long = "only")]
        only: Vec<String>,
        #[command(flatten)]
        policy: MetadataPolicy,
    },
    /// Verify, then publish (dry-run unless `--execute`). Running it again resumes.
    #[command(alias = "resume")]
    Publish {
        #[command(flatten)]
        source: Source,
        /// Actually upload. Without this nothing is uploaded.
        #[arg(long)]
        execute: bool,
        /// Ledger file (default: `<repo>/.releaseant/ledger.jsonl`).
        #[arg(long)]
        ledger: Option<PathBuf>,
        /// Longest total wait per run, in seconds (default 3600).
        #[arg(long)]
        max_wait: Option<u64>,
        /// Skip pre-upload verification of this crate (needs a matching `--reason`).
        #[arg(long = "no-verify-crate")]
        no_verify_crate: Vec<String>,
        /// Why the matching `--no-verify-crate` is skipped.
        #[arg(long)]
        reason: Vec<String>,
        /// Leave this crate out of the run (needs a matching `--exclude-reason`). Crates that need it
        /// still need it on the registry.
        #[arg(long = "exclude")]
        exclude: Vec<String>,
        /// Why the matching `--exclude` is left out; recorded in the ledger.
        #[arg(long = "exclude-reason")]
        exclude_reason: Vec<String>,
        /// Run only this crate (repeatable): every other crate of the plan is left out, recorded in
        /// the ledger as `not selected by --only`. Crates it needs must be on the registry already.
        /// The run is not tagged.
        #[arg(long = "only", conflicts_with = "exclude")]
        only: Vec<String>,
        #[command(flatten)]
        policy: MetadataPolicy,
        /// Keep the scratch directory.
        #[arg(long)]
        keep: bool,
        /// When the run has published everything, tag the commit `v<version>` on origin and read it
        /// back (with `--execute`; without it, check that the tag could be made). With `--only`
        /// there is no project tag: each selected crate on the registry gets `<crate>-v<version>`.
        #[arg(long)]
        tag: bool,
        /// The version to tag, when the crates are at several versions.
        #[arg(long, conflicts_with = "only")]
        tag_version: Option<semver::Version>,
        /// The project name in the tag message (default: the repository directory's name).
        #[arg(long)]
        tag_name: Option<String>,
        /// Publish a commit that is not the tip of origin's default branch (a real upload refuses it).
        #[arg(long)]
        allow_not_tip: bool,
        /// Refuse unless every CI run on the commit has finished and succeeded; waits for CI to
        /// finish. Exit status 3 if a run failed, 4 if CI gave no answer in time. Needs `gh`.
        #[arg(long)]
        require_green: bool,
        /// The GitHub `owner/name` whose CI to read (default: taken from origin's URL).
        #[arg(long, requires = "require_green")]
        github: Option<String>,
        /// Before any build or upload, refuse (exit 4) a crate whose `rust-version` is older than a
        /// dependency needs, as `plan --check-rust-version` does. Off by default.
        #[arg(long)]
        check_rust_version: bool,
        /// Before any build or upload, refuse (exit 4) a crate name that another owner holds, as `plan
        /// --check-names` does; a lookup that fails refuses too. Off by default.
        #[arg(long)]
        check_names: bool,
        /// A crates.io login that counts as ours for `--check-names` (repeatable, or comma-separated);
        /// adds to `[names] owners` in `releaseant.toml`.
        #[arg(long, value_delimiter = ',', requires = "check_names")]
        owner: Vec<String>,
        /// Longest wait for CI to finish, in seconds (default 2700).
        #[arg(long, default_value_t = 2700, requires = "require_green")]
        ci_wait: u64,
        /// Judge only these checks (comma-separated names, as branch protection lists them) instead of
        /// every run on the commit. Fails closed: a named check that is absent or not finished is no
        /// answer (exit 4), one that failed is red (exit 3), every other run is ignored. Without it,
        /// the checks that branch protection of `--protection-branch` requires are judged; if it
        /// requires none (or cannot be read), every run is, and a line says which rule ran.
        #[arg(long, value_delimiter = ',', requires = "require_green")]
        require_checks: Vec<String>,
        /// The branch whose protection names the required checks (default `main`).
        #[arg(long, default_value = "main", requires = "require_green")]
        protection_branch: String,
        /// After a run that did not end with every crate on the registry, run again, up to this many
        /// more times. Stops when the index, asked afresh, shows every crate at its version and not
        /// yanked (not on the tool's word); stops early for a held version or a checksum mismatch.
        #[arg(long, default_value_t = 0, requires = "execute")]
        retries: u32,
        /// Seconds to wait between runs with `--retries` (default 120).
        #[arg(long, default_value_t = 120)]
        retry_pause: u64,
        /// A crate the ledger shows as verified at this commit, no more than this many hours ago, is
        /// not built again (so a resume or a `--retries` run does not repeat the whole verification);
        /// the ledger records it as carried over. 0 verifies everything every time. Default 12.
        #[arg(long, default_value_t = 12)]
        reuse_verified_hours: u64,
        /// The directory CI put the declared artifacts in (paths in `[[artifact]]` are relative to it).
        #[arg(long)]
        artifacts_dir: Option<PathBuf>,
        /// Publish only the declared artifacts (stage and read back; images are tagged; no crate is
        /// published and there is no project tag). Needs `--artifacts-dir`.
        #[arg(
            long,
            requires = "artifacts_dir",
            conflicts_with_all = ["crates_only", "only", "exclude", "tag", "retries"]
        )]
        artifacts_only: bool,
        /// Publish only the crates; declared artifacts are left alone. Without this or
        /// `--artifacts-only`, a commit that declares artifacts publishes them with the crates; a real
        /// run of that kind needs `--artifacts-dir`, `--tag` and the whole plan.
        #[arg(long)]
        crates_only: bool,
        /// The GitHub `owner/name` the file artifacts go to, when the crates' `repository` does not
        /// say (default: taken from `repository` in Cargo.toml; refused when missing or in conflict).
        #[arg(long)]
        artifacts_repo: Option<String>,
    },
    /// Tag a published release: an annotated `v<version>` on the commit, pushed to origin and read
    /// back (dry-run unless `--execute`).
    Tag {
        #[command(flatten)]
        source: Source,
        /// The released version; the tag is `v<version>` (`<crate>-v<version>` with `--crate`).
        #[arg(long)]
        version: semver::Version,
        /// Tag one crate released on its own: `<crate>-v<version>`, not the whole-project tag.
        #[arg(long = "crate")]
        krate: Option<String>,
        /// The project name in the tag message (default: the repository directory's name).
        #[arg(long)]
        name: Option<String>,
        /// Actually create and push the tag. Without this nothing is written.
        #[arg(long)]
        execute: bool,
    },
    /// After a minor (or pre-1.0 breaking) bump is published and read back, find what still cites the
    /// old `X.Y` of the project's own crates (dependency requirements, `name@X.Y`, docs.rs links, in
    /// manifests, Markdown and Rust doc comments). Prints a patch; writes only with `--apply`. History
    /// (CHANGELOG, `changelog.d/`, `docs/design/`), quotes and narration are refused, not edited.
    /// Exit 3: the served version is not on `--old`, or no crate of the tree is at `--new`.
    CiteUpdate {
        /// The tree to read: a `git archive` copy or a worktree.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// The `X.Y` being left, e.g. 0.27.
        #[arg(long)]
        old: String,
        /// The `X.Y` being moved to, e.g. 0.28.
        #[arg(long)]
        new: String,
        /// The version the registry served before the bump; its `X.Y` must be `--old`.
        #[arg(long)]
        served: String,
        /// Also write the patch to this file.
        #[arg(long)]
        patch_out: Option<PathBuf>,
        /// Rewrite the files in `--root` (use a worktree, never a published copy).
        #[arg(long)]
        apply: bool,
    },
    /// Ask the index about every crate in the plan.
    Readback(Source),
    /// Yank a version this tool published (dry-run unless `--execute`).
    Yank {
        /// Crate name.
        name: String,
        /// Version to yank.
        version: semver::Version,
        /// `kind:text`, kind one of security, broken-build, wrong-contents, licence, other.
        #[arg(long)]
        reason: String,
        /// Ledger file recording the publish.
        #[arg(long)]
        ledger: PathBuf,
        /// Actually yank.
        #[arg(long)]
        execute: bool,
    },
}

/// An error that ends the command with this exit status.
#[derive(Debug)]
struct ExitWith(u8, String);

impl std::fmt::Display for ExitWith {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}

impl std::error::Error for ExitWith {}

/// `plan --check-rust-version`: print every finding; `Some` (exit 4) if any is an error.
fn refused_rust_version(
    prepared: &crate::pipeline::Prepared,
) -> Result<Option<ExitWith>, Box<dyn std::error::Error>> {
    refused_rust_version_with(prepared, &mut IndexRegistry(Index::new(&index_url())))
}

/// [`refused_rust_version`] against any registry.
fn refused_rust_version_with(
    prepared: &crate::pipeline::Prepared,
    idx: &mut dyn Registry,
) -> Result<Option<ExitWith>, Box<dyn std::error::Error>> {
    let found = crate::msrv::check_rust_versions(&prepared.meta, &prepared.plan, idx)?;
    let errors = found
        .iter()
        .filter(|f| f.severity == crate::msrv::Severity::Error)
        .count();
    for f in &found {
        println!("{f}");
    }
    if found.is_empty() {
        println!("rust-version: no dependency needs a newer Rust than its dependent declares");
    }
    Ok((errors > 0).then(|| {
        ExitWith(
            4,
            format!(
                "--check-rust-version: {errors} dependency need(s) a newer Rust than declared: not publishing"
            ),
        )
    }))
}

/// `plan --check-names`: print one line per crate; `Some` (exit 4) if any name is taken or unknown.
/// Asking who "we" are comes first, because without it every existing name would look taken.
fn refused_names(
    prepared: &crate::pipeline::Prepared,
    owner: &[String],
) -> Result<Option<ExitWith>, ExitWith> {
    refused_names_with(
        prepared,
        owner,
        &mut IndexRegistry(Index::new(&index_url())),
        &mut CratesIoOwners::new(crate::names::BASE),
    )
}

/// [`refused_names`] against any registry and owner source.
fn refused_names_with(
    prepared: &crate::pipeline::Prepared,
    owner: &[String],
    idx: &mut dyn Registry,
    owners: &mut dyn crate::names::OwnerSource,
) -> Result<Option<ExitWith>, ExitWith> {
    let ours: BTreeSet<String> = prepared
        .config
        .names
        .owners
        .iter()
        .chain(owner)
        .cloned()
        .collect();
    if ours.is_empty() {
        return Err(ExitWith(
            2,
            "--check-names: say whose crates are ours: --owner LOGIN, or [names] owners in releaseant.toml"
                .to_owned(),
        ));
    }
    let crates: Vec<(String, semver::Version)> = prepared
        .plan
        .order
        .iter()
        .map(|c| (c.name.clone(), c.version.clone()))
        .collect();
    let found = check_names(idx, owners, &crates, &ours);
    let mut bad = 0;
    for (name, state) in &found {
        println!("{}", describe_name(name, state));
        bad += usize::from(state.refuses());
    }
    Ok((bad > 0).then(|| {
        ExitWith(
            4,
            format!("--check-names: {bad} crate name(s) taken or unchecked: not publishing"),
        )
    }))
}

/// The `--require-green` guard: wait for the commit's CI and refuse unless it is green.
fn require_green(
    source: &Source,
    github: Option<String>,
    wait: u64,
    require_checks: &[String],
    protection_branch: &str,
) -> Result<(), ExitWith> {
    let slug = github.or_else(|| {
        let out = proc::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&source.repo)
                .args(["remote", "get-url", "origin"]),
            Tool::Git,
        )
        .ok()?;
        slug_of(&String::from_utf8_lossy(&out.stdout))
    });
    let slug = slug.ok_or_else(|| {
        ExitWith(
            2,
            "--require-green: origin is not a GitHub URL; name the repository with --github"
                .to_owned(),
        )
    })?;
    let short = &source.sha[..8.min(source.sha.len())];
    eprintln!("waiting for CI on {slug} {short} (up to {wait} s)");
    let (names, rule) = choose_checks(&mut GhProbe, &slug, protection_branch, require_checks);
    eprintln!("{rule}");
    let (wait, poll) = (Duration::from_secs(wait), Duration::from_secs(30));
    let verdict = match names {
        Some(names) => wait_checks(
            &mut GhProbe,
            &mut SystemClock,
            &slug,
            &source.sha,
            &names,
            wait,
            poll,
        ),
        None => wait_green(
            &mut GhProbe,
            &mut SystemClock,
            &slug,
            &source.sha,
            wait,
            poll,
        ),
    };
    match verdict {
        CiVerdict::Green => {
            eprintln!("CI is green on {short}");
            Ok(())
        }
        CiVerdict::Red(why) => Err(ExitWith(
            3,
            format!("CI is RED on {short} ({why}): not publishing"),
        )),
        CiVerdict::TimedOut(why) => Err(ExitWith(
            4,
            format!("CI gave no answer on {short} ({why}): not publishing"),
        )),
    }
}

pub(crate) fn work_dir(run_id: &str) -> PathBuf {
    std::env::temp_dir().join(format!("releaseant-{run_id}"))
}

/// Names a run and its scratch directory. The process id is part of it: two runs on the same commit in
/// the same second (a CI matrix, parallel tests) would otherwise share one scratch directory, and the
/// first to finish would delete the other's archive. A counter is part of it too, for runs in one
/// process (tests, a binary that wraps [`run`]): the process id cannot tell those apart.
pub(crate) fn run_id(sha: &str) -> String {
    static RUNS: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}-{}-{}",
        &sha[..8.min(sha.len())],
        now_unix(),
        std::process::id(),
        RUNS.fetch_add(1, Ordering::Relaxed)
    )
}

/// Run the command line `args` (the program name first, as `std::env::args_os()` gives them) and
/// return the process exit status: 0 success, 1 the command ran and reported a failure, 2 an error
/// (and clap's own usage errors).
pub fn run(args: Vec<OsString>) -> ExitCode {
    ExitCode::from(run_code(args))
}

/// [`run`], returning the exit status as a number so a test can compare it.
#[must_use]
pub fn run_code(args: Vec<OsString>) -> u8 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        // What `Cli::parse` does on a parse error, help or version request, minus the process exit.
        Err(e) => {
            let _ = e.print();
            return u8::try_from(e.exit_code()).unwrap_or(2);
        }
    };
    match real_main(cli) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("error: {e}");
            e.downcast_ref::<ExitWith>().map_or_else(
                || match e.downcast_ref::<PipelineError>() {
                    Some(PipelineError::NamesRefused(_) | PipelineError::RustVersion(_)) => 4,
                    _ => 2,
                },
                |x| x.0,
            )
        }
    }
}

fn real_main(cli: Cli) -> Result<bool, Box<dyn std::error::Error>> {
    let cargo = Cargo::from_env();
    match cli.command {
        Command::Plan {
            source: s,
            check_externals,
            exact,
            check_rust_version,
            exclude,
            only,
            registry,
            check_names,
            owner,
            policy,
        } => {
            let require = policy.set()?;
            let work = work_dir(&run_id(&s.sha));
            let prepared = prepare(&cargo, &s.repo, &s.sha, &work);
            // The metadata check reads files in the archive, so it runs before the scratch directory goes.
            let prepared = prepared
                .map_err(Box::<dyn std::error::Error>::from)
                .and_then(|mut p| {
                    if let Some(unknown) = exclude
                        .iter()
                        .find(|n| !p.plan.order.iter().any(|c| &c.name == *n))
                    {
                        return Err(format!("--exclude {unknown}: not in the publish plan").into());
                    }
                    if let Some(unknown) = only
                        .iter()
                        .find(|n| !p.plan.order.iter().any(|c| &c.name == *n))
                    {
                        return Err(format!("--only {unknown}: not in the publish plan").into());
                    }
                    let exclude: Vec<String> = if only.is_empty() {
                        exclude
                    } else {
                        p.plan
                            .order
                            .iter()
                            .map(|c| c.name.clone())
                            .filter(|n| !only.contains(n))
                            .collect()
                    };
                    p.plan = p.plan.without(&exclude.into_iter().collect());
                    let warnings = check_metadata(&p, &require)?;
                    // Inside the closure: packaging reads the archive, which goes afterwards.
                    let mut differences = Vec::new();
                    if exact {
                        let packaged = package_all(&cargo, &p, &work.join("target"))?;
                        let edges = crate::exact::packaged_edges(&p.plan, &packaged)?;
                        (p.plan, differences) = crate::exact::compare(&p.plan, &edges)?;
                    }
                    Ok((p, warnings, differences))
                });
            let _ = std::fs::remove_dir_all(&work);
            let (prepared, warnings, differences) = prepared?;
            print_warnings(&warnings);
            for d in &differences {
                eprintln!("EDGE DIFFERS: {d}");
            }
            if exact && differences.is_empty() {
                eprintln!("exact: the packaged manifests give the same edges");
            }
            if registry {
                let mut idx = IndexRegistry(Index::new(&index_url()));
                let states = readback(&prepared, &mut idx);
                for (c, (_, state)) in prepared.plan.order.iter().zip(&states) {
                    println!("{} {} ({})", c.name, c.version, describe_state(state));
                }
            } else {
                for c in &prepared.plan.order {
                    println!("{} {}", c.name, c.version);
                }
            }
            for a in &prepared.config.artifact {
                println!("{}", crate::artifact::describe(a));
            }
            let names_refused = if check_names {
                refused_names(&prepared, &owner)?
            } else {
                None
            };
            let msrv_refused = if check_rust_version {
                refused_rust_version(&prepared)?
            } else {
                None
            };
            if !check_externals {
                return msrv_refused
                    .or(names_refused)
                    .map_or(Ok(differences.is_empty()), |e| Err(e.into()));
            }
            let mut idx = IndexRegistry(Index::new(&index_url()));
            let missing = missing_externals(&prepared.meta, &prepared.plan, &mut idx)?;
            for m in &missing {
                println!("MISSING EXTERNAL: {m}");
            }
            if missing.is_empty() {
                println!("externals: every dependency outside the set is on the registry");
            }
            let crane_ok = if prepared
                .config
                .artifact
                .iter()
                .any(|a| a.kind == crate::artifact::Kind::Image)
            {
                match crate::images::Crane::from_env().version() {
                    Ok(v) => {
                        println!(
                            "externals: crane {v} is runnable (declared image artifacts need it)"
                        );
                        true
                    }
                    Err(why) => {
                        println!("MISSING EXTERNAL: crane ({why}); image artifacts are declared");
                        false
                    }
                }
            } else {
                true
            };
            if let Some(e) = msrv_refused.or(names_refused) {
                return Err(e.into());
            }
            Ok(missing.is_empty() && crane_ok && differences.is_empty())
        }
        Command::Verify {
            source: s,
            only,
            policy,
        } => {
            let require = policy.set()?;
            let work = work_dir(&run_id(&s.sha));
            let result = (|| -> Result<bool, PipelineError> {
                let prepared = prepare(&cargo, &s.repo, &s.sha, &work)?;
                let order = &prepared.plan.order;
                if let Some(unknown) = only.iter().find(|n| !order.iter().any(|c| &c.name == *n)) {
                    return Err(PipelineError::OnlyForUnknownCrate(unknown.clone()));
                }
                let skip: Vec<String> = order
                    .iter()
                    .map(|c| c.name.clone())
                    .filter(|n| !only.is_empty() && !only.contains(n))
                    .collect();
                print_warnings(&check_metadata(&prepared, &require)?);
                let packaged = package_all(&cargo, &prepared, &work.join("target"))?;
                let results = verify_set(&cargo, &packaged, &work.join("verify"), &skip)?;
                let mut ok = true;
                for (n, r) in results {
                    match r {
                        Ok(()) => println!("{n}: verified"),
                        Err(why) => {
                            ok = false;
                            println!("{n}: FAILED\n{why}");
                        }
                    }
                }
                Ok(ok)
            })();
            let _ = std::fs::remove_dir_all(&work);
            Ok(result?)
        }
        Command::Publish {
            source,
            execute,
            ledger,
            max_wait,
            no_verify_crate,
            reason,
            exclude,
            exclude_reason,
            only,
            policy,
            keep,
            tag,
            tag_version,
            tag_name,
            allow_not_tip,
            require_green: guard_ci,
            github,
            check_rust_version,
            check_names,
            owner,
            ci_wait,
            require_checks,
            protection_branch,
            retries,
            retry_pause,
            reuse_verified_hours,
            artifacts_dir,
            artifacts_only,
            crates_only,
            artifacts_repo,
        } => {
            let require_metadata = policy.set()?;
            if guard_ci {
                crate::ci::validate_check_names(&require_checks).map_err(|m| ExitWith(2, m))?;
                require_green(
                    &source,
                    github,
                    ci_wait,
                    &require_checks,
                    &protection_branch,
                )?;
            }
            if execute && !allow_not_tip {
                crate::source::check_tip(&source.repo, &source.sha)?;
            }
            if artifacts_only {
                let ledger_path =
                    ledger.unwrap_or_else(|| source.repo.join(".releaseant/ledger.jsonl"));
                // A dry run here opens no ledger, and leaves no `.releaseant/` behind.
                let _lock = execute
                    .then(|| LedgerLock::acquire(&ledger_path))
                    .transpose()?;
                return crate::artifacts_cmd::artifacts_only(
                    &cargo,
                    &crate::artifacts_cmd::Request {
                        repo: &source.repo,
                        sha: &source.sha,
                        ledger: &ledger_path,
                        artifacts_dir: artifacts_dir.as_deref(),
                        repo_override: artifacts_repo.as_deref(),
                        tag_version: tag_version.as_ref(),
                        execute,
                        max_wait,
                    },
                );
            }
            if no_verify_crate.len() != reason.len() {
                return Err("every --no-verify-crate needs its own --reason".into());
            }
            if exclude.len() != exclude_reason.len() {
                return Err("every --exclude needs its own --exclude-reason".into());
            }
            let excluded: Vec<Exception> = exclude
                .into_iter()
                .zip(exclude_reason)
                .map(|(krate, reason)| Exception { krate, reason })
                .collect();
            let any_excluded = !excluded.is_empty();
            let only_names = only.clone();
            let exceptions: Vec<Exception> = no_verify_crate
                .into_iter()
                .zip(reason)
                .map(|(krate, reason)| Exception { krate, reason })
                .collect();
            let ledger_path =
                ledger.unwrap_or_else(|| source.repo.join(".releaseant/ledger.jsonl"));
            let mut opts = Options {
                mode: if execute { Mode::Execute } else { Mode::DryRun },
                ..Options::default()
            };
            if let Some(s) = max_wait {
                opts.max_wait = Duration::from_secs(s);
            }
            // A commit that declares artifacts publishes them with the crates (unless --crates-only).
            let mixed = if crates_only {
                None
            } else {
                let m = crate::artifacts_cmd::Mixed::prepare(
                    &cargo,
                    &crate::artifacts_cmd::Request {
                        repo: &source.repo,
                        sha: &source.sha,
                        ledger: &ledger_path,
                        artifacts_dir: artifacts_dir.as_deref(),
                        repo_override: artifacts_repo.as_deref(),
                        tag_version: tag_version.as_ref(),
                        execute,
                        max_wait,
                    },
                )?;
                if m.is_some() && execute {
                    crate::artifacts_cmd::check_mixed_flags(
                        tag,
                        any_excluded || !only_names.is_empty(),
                    )?;
                }
                m
            };
            // Taken after the refusals above, which leave nothing behind, and before anything opens
            // the ledger. Held to the end of the command: retries, the tag record and artifacts too.
            let _lock = LedgerLock::acquire(&ledger_path)?;
            // The run id of the latest run: the tag record names it.
            let last_id = std::cell::RefCell::new(String::new());
            let owners_source = std::cell::RefCell::new(CratesIoOwners::new(crate::names::BASE));
            let mut attempt = || {
                let id = run_id(&source.sha);
                let work = work_dir(&id);
                *last_id.borrow_mut() = id.clone();
                let summary = publish(
                    &cargo,
                    &PublishArgs {
                        repo: &source.repo,
                        sha: &source.sha,
                        ledger: &ledger_path,
                        work: &work,
                        run_id: &id,
                        opts: opts.clone(),
                        exceptions: exceptions.clone(),
                        excluded: excluded.clone(),
                        only: only.clone(),
                        require_metadata: require_metadata.clone(),
                        on_warnings: Some(&|w| print_warnings(w)),
                        on_progress: Some(stderr_progress()),
                        reuse_verified: reuse_window(reuse_verified_hours),
                        check_rust_version,
                        name_check: check_names.then(|| NameCheck {
                            ours: owner.iter().cloned().collect(),
                            owners: &owners_source,
                        }),
                        hooks: mixed
                            .as_ref()
                            .map(|m| m as &dyn crate::pipeline::CrateStepHooks),
                    },
                    |dir, target| {
                        Box::new(CratesIo::new(
                            Cargo::from_env(),
                            dir.to_path_buf(),
                            target.to_path_buf(),
                        ))
                    },
                    &mut SystemClock,
                    &mut CargoAddCheck {
                        cargo: Cargo::from_env(),
                        scratch: work.join("consumer"),
                    },
                );
                if !keep {
                    let _ = std::fs::remove_dir_all(&work);
                }
                summary
            };
            let mut confirmed = true;
            let summary = if retries == 0 {
                attempt()?
            } else {
                let mut idx = IndexRegistry(Index::new(&index_url()));
                let done = until_visible(
                    retry_policy(retries, retry_pause),
                    &mut SystemClock,
                    &mut idx,
                    &mut attempt,
                    &|line| eprintln!("{line}"),
                );
                match &done.ended {
                    Ended::Confirmed => eprintln!(
                        "the registry shows every crate after {} run(s)",
                        done.attempts
                    ),
                    Ended::Stuck(why) => {
                        confirmed = false;
                        eprintln!("stopped, running again cannot fix this: {why}");
                    }
                    Ended::GaveUp(why) => {
                        confirmed = false;
                        eprintln!("gave up after {} run(s): {why}", done.attempts);
                    }
                }
                done.summary
                    .ok_or("no run got far enough to report; see the lines above")?
            };
            let id = last_id.into_inner();
            for (n, o) in &summary.report.outcomes {
                println!("{n}: {}", describe(o));
            }
            for (n, r) in &summary.consumer {
                match r {
                    Ok(()) => println!("{n}: consumer check passed"),
                    Err(why) => println!("{n}: consumer check FAILED\n{why}"),
                }
            }
            if let Some(why) = &summary.report.stopped {
                println!("run stopped (resumable): {why}");
            }
            if let Some(why) = &summary.after_crates {
                println!("artifacts not promoted (resumable): {why}");
            }
            if !execute {
                println!("dry run: nothing was uploaded (use --execute)");
            }
            // Forward slashes work on every platform and keep the output the same everywhere
            // (the default path would print as `.\.releaseant/ledger.jsonl` on Windows).
            println!(
                "ledger: {}",
                ledger_path.display().to_string().replace('\\', "/")
            );
            let published = confirmed
                && (summary.is_success() || (!execute && summary.report.stopped.is_none()));
            let tagged = !tag
                || tag_after_publish(
                    &TagAfter {
                        source: &source,
                        execute,
                        any_excluded,
                        only: &only_names,
                        version: tag_version.as_ref(),
                        name: tag_name,
                        ledger: &ledger_path,
                        run_id: &id,
                    },
                    &summary,
                );
            // The draft release goes public only on a tag that exists (created and read back above).
            let released = match mixed.as_ref().filter(|_| execute && published && tagged) {
                Some(m) => match m.finish() {
                    Ok(()) => true,
                    Err(why) => {
                        println!("PUBLISHED and tagged, but {why}; run the same command again");
                        false
                    }
                },
                None => true,
            };
            Ok(published && tagged && released)
        }
        Command::Tag {
            source,
            version,
            krate,
            name,
            execute,
        } => {
            let tag = krate
                .as_ref()
                .map_or_else(|| release_tag(&version), |k| crate_tag(k, &version));
            let name = krate.or(name).unwrap_or_else(|| project_name(&source.repo));
            let outcome = tag_release(&TagRequest {
                repo: &source.repo,
                tag: &tag,
                name: &name,
                version: &version,
                sha: &source.sha,
                execute,
                identity: None,
            })?;
            println!("{}", describe_tag(&outcome, &tag, &source.sha));
            Ok(true)
        }
        Command::CiteUpdate {
            root,
            old,
            new,
            served,
            patch_out,
            apply,
        } => {
            let report = crate::cite::run(&crate::cite::Request {
                root: &root,
                old: &old,
                new: &new,
                served: &served,
                apply,
            })
            .map_err(|e| ExitWith(3, e.to_string()))?;
            println!(
                "served {served} -> old {old}; new {new}; {} own crates ({} at {new}); files listed by {}",
                report.names.len(),
                report.at_new,
                report.listing
            );
            print!("{}", report.patch);
            for r in &report.refused {
                println!("refused: {}:{}: {}", r.file, r.line, r.why);
            }
            println!(
                "{} file(s) {}, {} refused",
                report.changed.len(),
                if apply {
                    "rewritten"
                } else {
                    "would change (dry run)"
                },
                report.refused.len()
            );
            if let Some(p) = patch_out {
                std::fs::write(&p, &report.patch)?;
            }
            Ok(true)
        }
        Command::Readback(s) => {
            let work = work_dir(&run_id(&s.sha));
            let prepared = prepare(&cargo, &s.repo, &s.sha, &work);
            let _ = std::fs::remove_dir_all(&work);
            let prepared = prepared?;
            let mut idx = IndexRegistry(Index::new(&index_url()));
            let mut ok = true;
            for (n, l) in readback(&prepared, &mut idx) {
                let word = match l {
                    Lookup::Present { checksum } => format!("present ({checksum})"),
                    Lookup::Absent => {
                        ok = false;
                        "ABSENT".to_owned()
                    }
                    Lookup::Unknown(why) => {
                        ok = false;
                        format!("UNKNOWN: {why}")
                    }
                };
                println!("{n}: {word}");
            }
            Ok(ok)
        }
        Command::Yank {
            name,
            version,
            reason,
            ledger,
            execute,
        } => {
            let _lock = LedgerLock::acquire(&ledger)?;
            let ledger = Ledger::open(ledger)?;
            let mut y = CargoYank {
                cargo,
                dir: Path::new(".").to_path_buf(),
            };
            match yank(
                &ledger,
                &mut SystemClock,
                &mut y,
                &name,
                &version,
                &reason,
                execute,
            )? {
                YankOutcome::WouldYank => {
                    println!("dry run: would yank {name}@{version} (use --execute)")
                }
                YankOutcome::Yanked => println!("yanked {name}@{version}"),
            }
            Ok(true)
        }
    }
}

fn describe(o: &Outcome) -> String {
    match o {
        Outcome::WouldUpload => "would upload".into(),
        Outcome::AlreadyPublished => "already published".into(),
        Outcome::Visible => "published and read back".into(),
        Outcome::Held => {
            "HELD: on the registry, but not uploaded by this tool from this commit".into()
        }
        Outcome::ChecksumMismatch { uploaded, index } => {
            format!("CHECKSUM MISMATCH (uploaded {uploaded}, index {index})")
        }
        Outcome::Missing => "MISSING from the index after upload".into(),
        Outcome::Failed(why) => format!("FAILED: {why}"),
        Outcome::Skipped { blocked_by } => format!("skipped (blocked by {blocked_by})"),
        Outcome::Interrupted(why) => format!("INTERRUPTED: {why}"),
        Outcome::NotAttempted => "not attempted".into(),
    }
}

fn describe_tag(o: &TagOutcome, tag: &str, sha: &str) -> String {
    match o {
        TagOutcome::WouldTag => {
            format!("would tag {tag} -> {sha} (dry run: nothing was created; use --execute)")
        }
        TagOutcome::AlreadyTagged => format!("already tagged {tag} -> {sha}"),
        TagOutcome::Tagged => format!("tagged {tag} -> {sha} (read back from origin)"),
    }
}

/// The repository directory's name, for the tag message.
fn project_name(repo: &Path) -> String {
    std::fs::canonicalize(repo)
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "release".to_owned())
}

/// What `publish --tag` needs beyond the summary.
struct TagAfter<'a> {
    source: &'a Source,
    execute: bool,
    any_excluded: bool,
    only: &'a [String],
    version: Option<&'a semver::Version>,
    name: Option<String>,
    ledger: &'a Path,
    run_id: &'a str,
}

/// Tag the release once a publish has put everything on the registry. `true` unless a tag that
/// should have been made was not; "not yet" and "not for this run" are reported and are not failures.
fn tag_after_publish(t: &TagAfter<'_>, summary: &Summary) -> bool {
    if !t.only.is_empty() {
        return tag_selected(t, summary);
    }
    if t.execute && !summary.is_success() {
        println!(
            "not tagged: the run did not finish; run the same command again to resume, it tags when done"
        );
        return true;
    }
    if t.any_excluded {
        println!(
            "not tagged: crates were excluded from this run; tag when the set is complete with \
             `releaseant tag --sha {} --version <version> --execute`",
            t.source.sha
        );
        return true;
    }
    let version = match release_version(&summary.plan, t.version) {
        Ok(v) => v,
        Err(why) => {
            println!(
                "{}not tagged: {why}",
                unless_dry(t.execute, "PUBLISHED but ")
            );
            return false;
        }
    };
    let name = t
        .name
        .clone()
        .unwrap_or_else(|| project_name(&t.source.repo));
    let tag = release_tag(&version);
    let outcome = tag_release(&TagRequest {
        repo: &t.source.repo,
        tag: &tag,
        name: &name,
        version: &version,
        sha: &t.source.sha,
        execute: t.execute,
        identity: None,
    });
    match outcome {
        Ok(o) => {
            println!("{}", describe_tag(&o, &tag, &t.source.sha));
            if o == TagOutcome::Tagged {
                record_tag(t, None, &version, &tag);
            }
            true
        }
        Err(why) => {
            println!(
                "{}not tagged: {why}\nfix that, then run `releaseant tag --sha {} --version {version} --execute`",
                unless_dry(t.execute, "PUBLISHED but "),
                t.source.sha
            );
            false
        }
    }
}

/// A partial run (`--only`) has no project tag: each selected crate that is on the registry gets
/// `<crate>-v<version>`, and a selected crate that is not is named and left untagged. `true` unless
/// a tag that should have been made was not.
fn tag_selected(t: &TagAfter<'_>, summary: &Summary) -> bool {
    let events = match Ledger::open(t.ledger).and_then(|l| l.read()) {
        Ok(e) => e,
        Err(e) => {
            println!(
                "{}not tagged: the ledger could not be read to check which commit published what: {e}",
                unless_dry(t.execute, "PUBLISHED but ")
            );
            return false;
        }
    };
    let (landed, missing) = landed_crates(
        &summary.plan,
        &summary.report.outcomes,
        t.execute,
        &t.source.sha,
        &events,
    );
    for (krate, why) in &missing {
        println!("not tagged: {krate} is not on the registry after this run ({why})");
    }
    let mut ok = true;
    for (krate, version) in landed {
        let tag = crate_tag(&krate, &version);
        let outcome = tag_release(&TagRequest {
            repo: &t.source.repo,
            tag: &tag,
            name: &krate,
            version: &version,
            sha: &t.source.sha,
            execute: t.execute,
            identity: None,
        });
        match outcome {
            Ok(o) => {
                println!("{}", describe_tag(&o, &tag, &t.source.sha));
                if o == TagOutcome::Tagged {
                    record_tag(t, Some(&krate), &version, &tag);
                }
            }
            Err(why) => {
                println!(
                    "{}not tagged: {why}\nfix that, then run `releaseant tag --sha {} --crate {krate} --version {version} --execute`",
                    unless_dry(t.execute, "PUBLISHED but "),
                    t.source.sha
                );
                ok = false;
            }
        }
    }
    ok
}

fn unless_dry(execute: bool, text: &'static str) -> &'static str {
    if execute { text } else { "" }
}

/// `--reuse-verified-hours`: how long a verification may be carried over; 0 turns carrying over off.
fn reuse_window(hours: u64) -> Option<Duration> {
    (hours > 0).then(|| Duration::from_secs(hours.saturating_mul(3600)))
}

/// `--retries N` runs again after a run that did not confirm, up to N more times, waiting
/// `--retry-pause` seconds between runs.
fn retry_policy(retries: u32, pause_secs: u64) -> RetryPolicy {
    RetryPolicy {
        attempts: retries.saturating_add(1),
        pause: Duration::from_secs(pause_secs),
    }
}

/// The ledger notes the tag; a failure to write it is reported, the tag itself stands.
fn record_tag(t: &TagAfter<'_>, krate: Option<&str>, version: &semver::Version, tag: &str) {
    let event = Event {
        ts: SystemClock.now_utc(),
        run: t.run_id.to_owned(),
        sha: t.source.sha.clone(),
        crate_name: krate.map(str::to_owned),
        version: Some(version.to_string()),
        event: EventKind::Tagged,
        detail: format!("{tag} read back from origin"),
    };
    if let Err(e) = Ledger::open(t.ledger).and_then(|l| l.append(&event)) {
        println!("warning: the tag stands but the ledger could not record it: {e}");
    }
}

/// `readback` only asks questions, so it needs no cargo.
struct IndexRegistry(Index);

impl Registry for IndexRegistry {
    fn lookup(&mut self, name: &str, version: &semver::Version) -> Lookup {
        self.0.lookup(name, version)
    }

    fn versions(&mut self, name: &str) -> Result<Vec<(semver::Version, bool)>, String> {
        self.0.versions(name)
    }

    fn version_infos(&mut self, name: &str) -> Result<Vec<crate::registry::VersionInfo>, String> {
        self.0.version_infos(name)
    }

    fn upload(&mut self, _: &str, _: &semver::Version) -> crate::registry::Upload {
        unreachable!("readback never uploads")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0 hours means no window at all (a window of zero seconds would still carry a verification
    // stamped in the very second of the run); any other number is that many hours.
    #[test]
    fn zero_reuse_hours_is_no_window_and_other_values_are_hours() {
        assert_eq!(reuse_window(0), None);
        assert_eq!(reuse_window(1), Some(Duration::from_secs(3600)));
        assert_eq!(reuse_window(12), Some(Duration::from_secs(12 * 3600)));
        assert_eq!(reuse_window(u64::MAX), Some(Duration::from_secs(u64::MAX)));
    }

    // `--retries N` is N more runs after the first; `--retry-pause` is the wait between runs, in seconds.
    #[test]
    fn retries_are_extra_runs_and_the_pause_is_the_given_seconds() {
        let p = retry_policy(2, 7);
        assert_eq!(p.attempts, 3);
        assert_eq!(p.pause, Duration::from_secs(7));
        assert_eq!(retry_policy(1, 120).pause, Duration::from_secs(120));
        assert_eq!(retry_policy(u32::MAX, 0).attempts, u32::MAX);
    }

    // The README states two defaults as numbers; a changed default must fail here.
    #[test]
    fn the_documented_flag_defaults_are_the_defaults() {
        let cli = Cli::try_parse_from([
            "releaseant",
            "publish",
            "--sha",
            "0123456789abcdef0123456789abcdef01234567",
            "--require-green",
        ])
        .unwrap();
        match cli.command {
            Command::Publish {
                reuse_verified_hours,
                retry_pause,
                ci_wait,
                ..
            } => {
                assert_eq!(ci_wait, 2700, "README: --ci-wait default 2700 seconds");
                assert_eq!(
                    crate::run::Options::default().max_wait.as_secs(),
                    3600,
                    "README: --max-wait default 3600 seconds"
                );
                assert_eq!(
                    reuse_verified_hours, 12,
                    "README: carried over within 12 hours"
                );
                assert_eq!(
                    retry_pause, 120,
                    "README: --retry-pause default 120 seconds"
                );
            }
            _ => panic!("publish parsed as another command"),
        }
    }

    // In one process (a test binary, a wrapper calling `run` from several threads) every run on the
    // same commit must get its own scratch directory, whatever the clock says.
    #[test]
    fn concurrent_runs_on_one_sha_get_distinct_scratch_directories() {
        const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
        let (threads, each) = (8, 50);
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::spawn(move || {
                    (0..each)
                        .map(|_| work_dir(&run_id(SHA)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let all: Vec<PathBuf> = handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect();
        let distinct: BTreeSet<&PathBuf> = all.iter().collect();
        assert_eq!(all.len(), threads * each);
        assert_eq!(distinct.len(), all.len(), "scratch directories repeat");
    }

    use crate::names::{Owner, OwnerSource};
    use crate::registry::fake::FakeRegistry;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    /// A committed workspace: `(name, rust-version, path dependencies)` per member. Returns the
    /// guard and the prepared plan of its only commit.
    fn prepared(
        members: &[(&str, Option<&str>, &[&str])],
    ) -> (tempfile::TempDir, crate::pipeline::Prepared) {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.name", "t"]);
        git(&repo, &["config", "user.email", "t@example.invalid"]);
        let list: Vec<String> = members.iter().map(|m| format!("\"{}\"", m.0)).collect();
        std::fs::write(
            repo.join("Cargo.toml"),
            format!(
                "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
                list.join(", ")
            ),
        )
        .unwrap();
        for (name, rv, deps) in members {
            let d = repo.join(name);
            std::fs::create_dir_all(d.join("src")).unwrap();
            let rv = rv
                .map(|v| format!("rust-version = \"{v}\"\n"))
                .unwrap_or_default();
            let dep_lines: String = deps
                .iter()
                .map(|x| format!("{x} = {{ path = \"../{x}\", version = \"0.1.0\" }}\n"))
                .collect();
            std::fs::write(
                d.join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\n{rv}\n[dependencies]\n{dep_lines}"
                ),
            )
            .unwrap();
            std::fs::write(d.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "fixture"]);
        let sha = git(&repo, &["rev-parse", "HEAD"]);
        let p = crate::pipeline::prepare(&Cargo::from_env(), &repo, &sha, &dir.path().join("work"))
            .unwrap();
        (dir, p)
    }

    fn refusal(r: Result<Option<ExitWith>, impl std::fmt::Debug>) -> Option<(u8, String)> {
        r.unwrap().map(|e| (e.0, e.1))
    }

    #[test]
    fn a_dependency_that_needs_a_newer_rust_is_refused_with_exit_4_and_its_count() {
        let (_g, p) = prepared(&[("zza", Some("1.70"), &["zzb"]), ("zzb", Some("1.80"), &[])]);
        let (code, text) =
            refusal(refused_rust_version_with(&p, &mut FakeRegistry::new())).unwrap();
        assert_eq!(code, 4);
        assert!(text.contains("1 dependency need(s)"), "{text}");

        let (_g, p) = prepared(&[
            ("zza", Some("1.70"), &["zzb", "zzc"]),
            ("zzb", Some("1.80"), &[]),
            ("zzc", Some("1.90"), &[]),
        ]);
        let (_, text) = refusal(refused_rust_version_with(&p, &mut FakeRegistry::new())).unwrap();
        assert!(text.contains("2 dependency need(s)"), "{text}");
    }

    #[test]
    fn dependencies_that_fit_the_declared_rust_are_not_refused() {
        let (_g, p) = prepared(&[("zza", Some("1.80"), &["zzb"]), ("zzb", Some("1.70"), &[])]);
        assert_eq!(
            refusal(refused_rust_version_with(&p, &mut FakeRegistry::new())),
            None
        );
    }

    /// Owners by crate name.
    struct Owners(std::collections::BTreeMap<String, Vec<Owner>>);

    impl OwnerSource for Owners {
        fn owners(&mut self, name: &str) -> Result<Vec<Owner>, String> {
            Ok(self.0.get(name).cloned().unwrap_or_default())
        }
    }

    fn user(login: &str) -> Owner {
        Owner {
            kind: "user".into(),
            login: login.into(),
        }
    }

    /// A registry in which each named crate exists, at a version the plan does not publish.
    fn taken(names: &[&str]) -> (FakeRegistry, Owners) {
        let mut reg = FakeRegistry::new();
        let mut owners = std::collections::BTreeMap::new();
        for n in names {
            reg = reg.with_published(n, "9.9.9");
            owners.insert((*n).to_owned(), vec![user("someone-else")]);
        }
        (reg, Owners(owners))
    }

    #[test]
    fn taken_names_are_refused_with_exit_4_and_how_many() {
        let (_g, p) = prepared(&[("zza", None, &[]), ("zzb", None, &[])]);
        let me = ["me".to_owned()];

        let (mut reg, mut own) = taken(&["zza", "zzb"]);
        let (code, text) = refusal(refused_names_with(&p, &me, &mut reg, &mut own)).unwrap();
        assert_eq!(code, 4);
        assert!(text.contains("2 crate name(s)"), "{text}");

        let (mut reg, mut own) = taken(&["zza"]);
        let (_, text) = refusal(refused_names_with(&p, &me, &mut reg, &mut own)).unwrap();
        assert!(text.contains("1 crate name(s)"), "{text}");

        let (mut reg, mut own) = taken(&[]);
        assert_eq!(
            refusal(refused_names_with(&p, &me, &mut reg, &mut own)),
            None
        );
    }

    #[test]
    fn a_name_whose_owner_is_ours_is_not_refused_and_nobody_to_compare_with_is_exit_2() {
        let (_g, p) = prepared(&[("zza", None, &[])]);
        let (mut reg, mut own) = taken(&["zza"]);
        own.0.insert("zza".into(), vec![user("Me")]);
        assert_eq!(
            refusal(refused_names_with(
                &p,
                &["me".to_owned()],
                &mut reg,
                &mut own
            )),
            None
        );
        let e = refused_names_with(&p, &[], &mut reg, &mut own).unwrap_err();
        assert_eq!(e.0, 2);
    }

    #[test]
    fn unless_dry_gives_the_text_only_for_a_real_run() {
        assert_eq!(unless_dry(true, "PUBLISHED but "), "PUBLISHED but ");
        assert_eq!(unless_dry(false, "PUBLISHED but "), "");
    }

    /// Answers every request with `body` as the index file, until the test process ends.
    fn serve_index(body: &'static str) -> String {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        format!("http://127.0.0.1:{port}")
    }

    #[test]
    fn the_readback_registry_reports_the_versions_the_index_lists() {
        let base = serve_index(
            "{\"name\":\"zzidx\",\"vers\":\"0.1.0\",\"cksum\":\"aa\",\"yanked\":false,\"rust_version\":\"1.70\"}\n\
             {\"name\":\"zzidx\",\"vers\":\"0.2.0\",\"cksum\":\"bb\",\"yanked\":true}\n",
        );
        let mut idx = IndexRegistry(Index::new(&base));
        let v = idx.versions("zzidx").unwrap();
        assert_eq!(
            v,
            vec![
                (semver::Version::new(0, 1, 0), false),
                (semver::Version::new(0, 2, 0), true)
            ]
        );
        let infos = idx.version_infos("zzidx").unwrap();
        assert_eq!(infos.len(), 2);
        assert_eq!(infos[0].rust_version.as_deref(), Some("1.70"));
        assert!(infos[1].yanked);
    }
}
