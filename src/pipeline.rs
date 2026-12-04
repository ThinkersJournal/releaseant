//! prepare -> package -> verify -> run -> consumer checks (DESIGN section 3).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use semver::Version;

use crate::cargo::{Cargo, CargoError};
use crate::clock::parse_utc;
use crate::config::{self, Config, ConfigError};
use crate::externals::{ExternalsError, MissingExternal, missing_externals};
use crate::ledger::{Event, EventKind, Ledger, LedgerError};
use crate::metadata::Metadata;
use crate::msrv::{Finding, MsrvError, Severity, check_rust_versions};
use crate::names::{NameState, OwnerSource, check_names, describe as describe_name};
use crate::plan::{Plan, PlanError, plan};
use crate::preflight::{self, Problem};
use crate::progress::{ProgressSink, observer};
use crate::registry::{Clock, Lookup, Registry};
use crate::run::{Mode, Options, Outcome, Report, RunContext, RunError, run};
use crate::source::{self, SourceError};
use crate::verify::{PackagedCrate, verify_set_observed};

/// A recorded exception to a rule: this crate skips pre-upload verification, for this reason.
#[derive(Debug, Clone)]
pub struct Exception {
    /// The crate.
    pub krate: String,
    /// Why. Must not be blank.
    pub reason: String,
}

/// Why the pipeline stopped before or around the run.
#[derive(Debug)]
pub enum PipelineError {
    /// Archiving the commit failed.
    Source(SourceError),
    /// A cargo step failed.
    Cargo(CargoError),
    /// The plan could not be made.
    Plan(PlanError),
    /// The run could not start or write its record.
    Run(RunError),
    /// The ledger failed.
    Ledger(LedgerError),
    /// File system trouble.
    Io(io::Error),
    /// Pre-upload verification failed for these crates; nothing was uploaded.
    VerifyFailed(Vec<(String, String)>),
    /// An exception has no reason.
    ExceptionWithoutReason(String),
    /// An exception names a crate that is not in the plan.
    ExceptionForUnknownCrate(String),
    /// An exclusion has no reason.
    ExclusionWithoutReason(String),
    /// An exclusion names a crate that is not in the publish plan.
    ExclusionForUnknownCrate(String),
    /// `--only` names a crate that is not in the publish plan.
    OnlyForUnknownCrate(String),
    /// `--only` and `--exclude` were both given (one way to say which crates are left out).
    OnlyWithExclusions,
    /// The registry could not be asked about the external dependencies.
    Externals(ExternalsError),
    /// Dependencies outside the set that the registry cannot satisfy; nothing was uploaded.
    MissingExternals(Vec<MissingExternal>),
    /// Crates in the plan whose publish metadata is incomplete; nothing was uploaded.
    Metadata(Vec<Problem>),
    /// The commit's `releaseant.toml` cannot be used; nothing was uploaded.
    Config(ConfigError),
    /// `--check-rust-version` could not finish (the registry was unreachable); nothing was uploaded.
    Msrv(MsrvError),
    /// Crates whose `rust-version` is older than a dependency needs; nothing was uploaded.
    RustVersion(Vec<Finding>),
    /// `--check-names` could not tell whose crates are ours; nothing was uploaded.
    NamesNoOwners,
    /// Crate names that another owner holds, or that could not be checked; nothing was uploaded.
    NamesRefused(Vec<(String, NameState)>),
    /// An artifact is not confirmed on its target; no crate was uploaded.
    ArtifactsNotStaged(String),
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => write!(f, "{e}"),
            Self::Cargo(e) => write!(f, "{e}"),
            Self::Plan(e) => write!(f, "{e}"),
            Self::Run(e) => write!(f, "{e}"),
            Self::Ledger(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "I/O: {e}"),
            Self::VerifyFailed(v) => {
                write!(f, "verification failed; nothing was uploaded:")?;
                for (n, why) in v {
                    write!(f, "\n--- {n}\n{why}")?;
                }
                Ok(())
            }
            Self::ExceptionWithoutReason(c) => {
                write!(f, "skipping verification of {c} needs a non-empty reason")
            }
            Self::ExceptionForUnknownCrate(c) => {
                write!(f, "exception names {c}, which is not in the publish plan")
            }
            Self::ExclusionWithoutReason(c) => {
                write!(f, "excluding {c} needs a non-empty reason")
            }
            Self::ExclusionForUnknownCrate(c) => {
                write!(f, "exclusion names {c}, which is not in the publish plan")
            }
            Self::OnlyForUnknownCrate(c) => {
                write!(f, "--only names {c}, which is not in the publish plan")
            }
            Self::OnlyWithExclusions => {
                write!(f, "--only and --exclude cannot be combined")
            }
            Self::Externals(e) => write!(f, "{e}"),
            Self::Config(e) => write!(f, "{e}"),
            Self::Msrv(e) => write!(f, "{e}"),
            Self::RustVersion(v) => {
                write!(
                    f,
                    "a dependency needs a newer Rust than a crate declares; nothing was uploaded:"
                )?;
                for x in v {
                    write!(
                        f,
                        "
  {x}"
                    )?;
                }
                Ok(())
            }
            Self::NamesNoOwners => write!(
                f,
                "--check-names: say whose crates are ours: --owner LOGIN, or [names] owners in releaseant.toml"
            ),
            Self::NamesRefused(v) => {
                write!(f, "crate names taken or unchecked; nothing was uploaded:")?;
                for (name, state) in v {
                    write!(
                        f,
                        "
  {}",
                        describe_name(name, state)
                    )?;
                }
                Ok(())
            }
            Self::ArtifactsNotStaged(why) => {
                write!(f, "artifacts are not staged; no crate was uploaded: {why}")
            }
            Self::Metadata(v) => {
                write!(
                    f,
                    "publish metadata is incomplete for {} problem(s); nothing was uploaded. \
                     Fix these in the crates' Cargo.toml files and commit:",
                    v.len()
                )?;
                for p in v {
                    write!(f, "\n  {p}")?;
                }
                Ok(())
            }
            Self::MissingExternals(v) => {
                write!(
                    f,
                    "dependencies outside the set are not on the registry; nothing was uploaded:"
                )?;
                for m in v {
                    write!(
                        f,
                        "
  {m}"
                    )?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for PipelineError {}

macro_rules! from_err {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for PipelineError { fn from(e: $t) -> Self { Self::$v(e) } }
    )*};
}
from_err!(SourceError => Source, CargoError => Cargo, PlanError => Plan, RunError => Run,
          LedgerError => Ledger, io::Error => Io, ExternalsError => Externals,
          ConfigError => Config, MsrvError => Msrv);

/// A commit archived and planned.
#[derive(Debug)]
pub struct Prepared {
    /// The `git archive` directory.
    pub dir: PathBuf,
    /// The publish plan.
    pub plan: Plan,
    /// The workspace metadata the plan came from.
    pub meta: Metadata,
    /// The commit's `releaseant.toml` (the default when it has none).
    pub config: Config,
}

/// Archive `sha` from `repo` into `work/src` and plan it.
///
/// # Errors
/// See [`PipelineError`].
pub fn prepare(
    cargo: &Cargo,
    repo: &Path,
    sha: &str,
    work: &Path,
) -> Result<Prepared, PipelineError> {
    let dir = work.join("src");
    source::archive(repo, sha, &dir)?;
    let meta = cargo.metadata(&dir)?;
    let plan = plan(&meta)?;
    let config = config::load(&dir)?;
    Ok(Prepared {
        dir,
        plan,
        meta,
        config,
    })
}

/// Refuse a plan whose crates are missing metadata the registry refuses to publish without, naming
/// every error of every crate; the quality fields it accepts without come back as warnings, and
/// `require` (the command line's) together with the commit's `releaseant.toml` turn the named ones
/// into errors (see [`preflight`]). Run it while the archive directory exists: it also checks that
/// each readme and licence file is there.
///
/// # Errors
/// [`PipelineError::Metadata`] with all the errors.
pub fn check_metadata(
    prepared: &Prepared,
    require: &BTreeSet<String>,
) -> Result<Vec<Problem>, PipelineError> {
    let mut require = require.clone();
    require.extend(prepared.config.required());
    let report = preflight::problems(&prepared.meta, &prepared.plan, &require);
    if report.errors.is_empty() {
        Ok(report.warnings)
    } else {
        Err(PipelineError::Metadata(report.errors))
    }
}

/// Package the whole plan in one cargo call.
///
/// # Errors
/// [`PipelineError::Cargo`].
pub fn package_all(
    cargo: &Cargo,
    prepared: &Prepared,
    target_dir: &Path,
) -> Result<Vec<PackagedCrate>, PipelineError> {
    let set: Vec<(String, Version)> = prepared
        .plan
        .order
        .iter()
        .map(|c| (c.name.clone(), c.version.clone()))
        .collect();
    let files = cargo.package_set(&prepared.dir, &set, target_dir)?;
    Ok(set
        .into_iter()
        .zip(files)
        .map(|((name, _), crate_file)| PackagedCrate { name, crate_file })
        .collect())
}

/// Builds a freshly created consumer project that depends on a published crate.
pub trait ConsumerCheck {
    /// `cargo add name@=version` into an empty project and `cargo check` it.
    ///
    /// # Errors
    /// Cargo's output if either step fails.
    fn check(&mut self, name: &str, version: &Version) -> Result<(), String>;
}

/// The real consumer check.
pub struct CargoAddCheck {
    /// The cargo to use.
    pub cargo: Cargo,
    /// A directory to create the throwaway project in.
    pub scratch: PathBuf,
}

impl ConsumerCheck for CargoAddCheck {
    fn check(&mut self, name: &str, version: &Version) -> Result<(), String> {
        let dir = self.scratch.join(format!("consumer-{name}-{version}"));
        let _ = fs::remove_dir_all(&dir);
        let io = |e: io::Error| e.to_string();
        fs::create_dir_all(dir.join("src")).map_err(io)?;
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"consumer-check\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .map_err(io)?;
        fs::write(dir.join("src/lib.rs"), "").map_err(io)?;
        let spec = format!("{name}@={version}");
        for args in [vec!["add", spec.as_str()], vec!["check"]] {
            let cargo = self.cargo.without_registry_tokens();
            let out = cargo.run(&dir, &args).map_err(io)?;
            if !out.success {
                return Err(format!("`cargo {}` failed:\n{}", args.join(" "), out.text));
            }
        }
        Ok(())
    }
}

/// The ledger reason for a crate left out because `--only` named others.
pub const NOT_SELECTED: &str = "not selected by --only";

/// The crates of `plan` whose verification can be carried over (see [`PublishArgs::reuse_verified`]),
/// each with where it is carried from. Anything unreadable, unparseable or too old means "verify".
fn carried_verifications(
    ledger: &Ledger,
    clock: &mut dyn Clock,
    args: &PublishArgs<'_>,
    plan: &Plan,
    already_skipped: &[String],
) -> Vec<(String, String)> {
    let Some(window) = args.reuse_verified else {
        return Vec::new();
    };
    let Some(now) = parse_utc(&clock.now_utc()) else {
        return Vec::new();
    };
    let Ok(events) = ledger.read() else {
        return Vec::new();
    };
    let window = i64::try_from(window.as_secs()).unwrap_or(i64::MAX);
    plan.order
        .iter()
        .filter(|c| !already_skipped.contains(&c.name))
        .filter_map(|c| {
            let version = c.version.to_string();
            // The latest verification of this crate and version at this commit.
            let e = events.iter().rev().find(|e| {
                e.event == EventKind::Verified
                    && e.sha == args.sha
                    && e.crate_name.as_deref() == Some(c.name.as_str())
                    && e.version.as_deref() == Some(version.as_str())
            })?;
            let at = parse_utc(&e.ts)?;
            (now >= at && now - at <= window)
                .then(|| (c.name.clone(), format!("run {} at {}", e.run, e.ts)))
        })
        .collect()
}

/// The registry state of a planned crate, as `plan --registry` prints it.
#[must_use]
pub fn describe_state(lookup: &Lookup) -> String {
    match lookup {
        Lookup::Present { .. } => "on registry".to_owned(),
        Lookup::Absent => "not on registry".to_owned(),
        Lookup::Unknown(why) => format!("registry unknown: {why}"),
    }
}

/// Shows metadata warnings to the person running the command.
pub type WarningSink<'a> = &'a dyn Fn(&[Problem]);

/// `--check-names` for [`publish`]: who counts as ours, and where owners come from.
pub struct NameCheck<'a> {
    /// Logins named on the command line; the commit's `[names] owners` are added.
    pub ours: BTreeSet<String>,
    /// The owners source (crates.io's web API in a real run).
    pub owners: &'a std::cell::RefCell<dyn OwnerSource + 'a>,
}

/// Steps a mixed release runs around the crates' run (`docs/ARTIFACTS-DESIGN.md` section 7).
pub trait CrateStepHooks {
    /// Before the first crate is uploaded (execute only): stage the artifacts. An error stops the
    /// publish with nothing uploaded.
    ///
    /// # Errors
    /// Why the artifacts are not staged.
    fn before_crates(&self, ctx: &RunContext) -> Result<(), String>;
    /// After every crate is published and read back (execute only): promote the images. An error
    /// is reported in [`Summary::after_crates`] and the release is not a success.
    ///
    /// # Errors
    /// Why the artifacts could not be promoted.
    fn after_crates(&self, ctx: &RunContext) -> Result<(), String>;
}

/// Inputs to [`publish`].
pub struct PublishArgs<'a> {
    /// The repository to publish from.
    pub repo: &'a Path,
    /// The full commit SHA.
    pub sha: &'a str,
    /// The ledger file.
    pub ledger: &'a Path,
    /// A scratch directory (created if missing).
    pub work: &'a Path,
    /// Run identifier for ledger events.
    pub run_id: &'a str,
    /// Run options (mode, waits).
    pub opts: Options,
    /// Recorded exceptions to verification.
    pub exceptions: Vec<Exception>,
    /// Crates left out of this run on purpose, each with its reason (recorded in the ledger).
    pub excluded: Vec<Exception>,
    /// Run only these crates: every other crate of the plan is left out, recorded as excluded with
    /// the reason [`NOT_SELECTED`]. Empty means the whole plan. Cannot be combined with `excluded`.
    pub only: Vec<String>,
    /// Metadata fields that are only warnings unless named here (see [`preflight::REQUIRABLE`]).
    pub require_metadata: BTreeSet<String>,
    /// Called with the metadata warnings as soon as they are known, before anything is built or
    /// uploaded, so a run that fails later has still shown them.
    pub on_warnings: Option<WarningSink<'a>>,
    /// Called with one line of text per step as the run goes (packaging, each verification, and
    /// a line for every ledger event), so a long run is not silent.
    pub on_progress: Option<ProgressSink>,
    /// Carry over a verification: a crate the ledger shows as `verified` at this SHA and version no
    /// longer than this long ago is not built again (a resume after a rate limit would otherwise
    /// repeat the whole verification). The ledger records each carried crate as `verified` with
    /// the run and time it is carried from. `None` verifies every crate every time.
    pub reuse_verified: Option<Duration>,
    /// Refuse before any upload a crate whose `rust-version` is older than a dependency needs (see
    /// [`crate::msrv`]). Notes are shown through `on_progress` and do not refuse.
    pub check_rust_version: bool,
    /// Refuse before any upload a crate name that another owner holds (see [`crate::names`]).
    /// `None` does not ask.
    pub name_check: Option<NameCheck<'a>>,
    /// Artifact steps before and after the crates (a mixed release); `None` is crates only.
    pub hooks: Option<&'a dyn CrateStepHooks>,
}

/// What a publish did.
#[derive(Debug)]
pub struct Summary {
    /// The run's per-crate outcomes.
    pub report: Report,
    /// Pre-upload verification result per verified crate.
    pub verified: Vec<(String, Result<(), String>)>,
    /// Consumer-check result per exception crate that became visible.
    pub consumer: Vec<(String, Result<(), String>)>,
    /// The plan that was run, without any excluded crates.
    pub plan: Plan,
    /// Metadata problems that did not stop the run (quality fields the registry accepts without).
    pub warnings: Vec<Problem>,
    /// Why the steps after the crates (promoting images) did not finish, if they did not.
    pub after_crates: Option<String>,
}

impl Summary {
    /// The run succeeded, every consumer check passed and the steps after the crates finished.
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.report.is_success()
            && self.consumer.iter().all(|(_, r)| r.is_ok())
            && self.after_crates.is_none()
    }
}

fn record(
    ledger: &Ledger,
    clock: &mut dyn Clock,
    args: &PublishArgs<'_>,
    kind: EventKind,
    krate: Option<(&str, &Version)>,
    detail: &str,
) -> Result<(), LedgerError> {
    ledger.append(&Event {
        ts: clock.now_utc(),
        run: args.run_id.to_owned(),
        sha: args.sha.to_owned(),
        crate_name: krate.map(|(n, _)| n.to_owned()),
        version: krate.map(|(_, v)| v.to_string()),
        event: kind,
        detail: detail.to_owned(),
    })
}

/// Archive, plan, package, verify, run, and check exceptions as a consumer.
///
/// `make_registry` receives the archive directory and cargo's target directory. In dry-run mode
/// everything local still happens (packaging and verification are builds, not uploads) and the
/// registry is only asked questions.
///
/// # Errors
/// See [`PipelineError`]. A verification failure returns before the run starts.
pub fn publish(
    cargo: &Cargo,
    args: &PublishArgs<'_>,
    make_registry: impl FnOnce(&Path, &Path) -> Box<dyn Registry>,
    clock: &mut dyn Clock,
    consumer: &mut dyn ConsumerCheck,
) -> Result<Summary, PipelineError> {
    for e in &args.exceptions {
        if e.reason.trim().is_empty() {
            return Err(PipelineError::ExceptionWithoutReason(e.krate.clone()));
        }
    }
    for e in &args.excluded {
        if e.reason.trim().is_empty() {
            return Err(PipelineError::ExclusionWithoutReason(e.krate.clone()));
        }
    }
    fs::create_dir_all(args.work)?;
    if !args.only.is_empty() && !args.excluded.is_empty() {
        return Err(PipelineError::OnlyWithExclusions);
    }
    let mut prepared = prepare(cargo, args.repo, args.sha, args.work)?;
    let mut left_out = args.excluded.clone();
    if !args.only.is_empty() {
        if let Some(unknown) = args
            .only
            .iter()
            .find(|n| !prepared.plan.order.iter().any(|c| &c.name == *n))
        {
            return Err(PipelineError::OnlyForUnknownCrate(unknown.clone()));
        }
        left_out.extend(
            prepared
                .plan
                .order
                .iter()
                .filter(|c| !args.only.contains(&c.name))
                .map(|c| Exception {
                    krate: c.name.clone(),
                    reason: NOT_SELECTED.to_owned(),
                }),
        );
    }
    for e in &left_out {
        if !prepared.plan.order.iter().any(|c| c.name == e.krate) {
            return Err(PipelineError::ExclusionForUnknownCrate(e.krate.clone()));
        }
    }
    // Remember the versions before the crates leave the plan; the ledger names them.
    let excluded: Vec<(&Exception, Version)> = left_out
        .iter()
        .filter_map(|e| {
            let v = prepared.plan.order.iter().find(|c| c.name == e.krate)?;
            Some((e, v.version.clone()))
        })
        .collect();
    let names = left_out.iter().map(|e| e.krate.clone()).collect();
    prepared.plan = prepared.plan.without(&names);
    for e in &args.exceptions {
        if !prepared.plan.order.iter().any(|c| c.name == e.krate) {
            return Err(PipelineError::ExceptionForUnknownCrate(e.krate.clone()));
        }
    }
    // Before anything else: a crate the registry would refuse at upload leaves a half-published set.
    let warnings = check_metadata(&prepared, &args.require_metadata)?;
    if let Some(show) = args.on_warnings {
        show(&warnings);
    }
    let target_dir = args.work.join("target");
    let mut registry = make_registry(&prepared.dir, &target_dir);
    // Before anything is written or built: a dependency outside the set that the registry cannot
    // satisfy means the dependent cannot be published yet (it would fail at package or upload).
    let missing = missing_externals(&prepared.meta, &prepared.plan, registry.as_mut())?;
    if !missing.is_empty() {
        return Err(PipelineError::MissingExternals(missing));
    }
    if args.check_rust_version {
        let found = check_rust_versions(&prepared.meta, &prepared.plan, registry.as_mut())?;
        if let Some(sink) = &args.on_progress {
            for x in found.iter().filter(|x| x.severity == Severity::Note) {
                sink(&x.to_string());
            }
        }
        let errors: Vec<Finding> = found
            .into_iter()
            .filter(|x| x.severity == Severity::Error)
            .collect();
        if !errors.is_empty() {
            return Err(PipelineError::RustVersion(errors));
        }
    }
    if let Some(nc) = &args.name_check {
        let ours: BTreeSet<String> = nc
            .ours
            .iter()
            .chain(&prepared.config.names.owners)
            .cloned()
            .collect();
        if ours.is_empty() {
            return Err(PipelineError::NamesNoOwners);
        }
        let crates: Vec<(String, Version)> = prepared
            .plan
            .order
            .iter()
            .map(|c| (c.name.clone(), c.version.clone()))
            .collect();
        let found = check_names(
            registry.as_mut(),
            &mut *nc.owners.borrow_mut(),
            &crates,
            &ours,
        );
        if let Some(sink) = &args.on_progress {
            for (name, state) in &found {
                sink(&format!("names: {}", describe_name(name, state)));
            }
        }
        let refused: Vec<(String, NameState)> =
            found.into_iter().filter(|(_, s)| s.refuses()).collect();
        if !refused.is_empty() {
            return Err(PipelineError::NamesRefused(refused));
        }
    }
    let mut ledger = Ledger::open(args.ledger)?;
    if let Some(sink) = &args.on_progress {
        ledger = ledger.observed_by(observer(sink.clone()));
    }
    let say = |line: String| {
        if let Some(sink) = &args.on_progress {
            sink(&line);
        }
    };
    let version_of = |name: &str| {
        prepared
            .plan
            .order
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.version.clone())
            .expect("checked above")
    };
    for (e, v) in &excluded {
        record(
            &ledger,
            clock,
            args,
            EventKind::Exception,
            Some((&e.krate, v)),
            &format!("excluded from this run: {}", e.reason),
        )?;
    }
    for e in &args.exceptions {
        let v = version_of(&e.krate);
        record(
            &ledger,
            clock,
            args,
            EventKind::Exception,
            Some((&e.krate, &v)),
            &format!("verification skipped: {}", e.reason),
        )?;
    }

    say(format!("packaging {} crates", prepared.plan.order.len()));
    let package_began = Instant::now();
    let packaged = package_all(cargo, &prepared, &target_dir)?;
    let package_took = package_began.elapsed().as_secs_f64();
    let mut skip: Vec<String> = args.exceptions.iter().map(|e| e.krate.clone()).collect();
    let carried = carried_verifications(&ledger, clock, args, &prepared.plan, &skip);
    if !carried.is_empty() {
        say(format!(
            "verification carried over from the ledger for {} of {} crates",
            carried.len(),
            prepared.plan.order.len()
        ));
    }
    skip.extend(carried.iter().map(|(n, _)| n.clone()));
    let starts: RefCell<Vec<(String, Instant)>> = RefCell::new(Vec::new());
    let verify_began = Instant::now();
    // A crate that passes is recorded as `verified` at once, not when the whole set is done: a set
    // that fails at its 40th crate keeps the 39 passes, so a retry at the same commit carries them
    // over instead of building them again.
    let ledger_failure: RefCell<Option<LedgerError>> = RefCell::new(None);
    let verified = verify_set_observed(
        cargo,
        &packaged,
        &args.work.join("verify"),
        &skip,
        &|name, i, total| {
            starts.borrow_mut().push((name.to_owned(), Instant::now()));
            say(format!("verifying {name} ({i} of {total})"));
        },
        &mut |name, result| {
            if result.is_ok()
                && let Err(e) = record(
                    &ledger,
                    clock,
                    args,
                    EventKind::Verified,
                    Some((name, &version_of(name))),
                    "",
                )
            {
                *ledger_failure.borrow_mut() = Some(e);
                return Err(io::Error::other(
                    "the ledger could not record a verification",
                ));
            }
            Ok(())
        },
    );
    if let Some(e) = ledger_failure.into_inner() {
        return Err(e.into());
    }
    let verified = verified?;
    let verify_ended = Instant::now();
    // Timing notes first, so a run whose verification failed still says where its time went.
    record(
        &ledger,
        clock,
        args,
        EventKind::Phase,
        None,
        &format!("package took {package_took:.1}s"),
    )?;
    let starts = starts.into_inner();
    let at = |t: Instant| t.duration_since(verify_began).as_secs_f64();
    for (i, (name, began)) in starts.iter().enumerate() {
        let ended = starts.get(i + 1).map_or(verify_ended, |(_, t)| *t);
        let v = version_of(name);
        let note = format!(
            "verify (cargo check) took {:.1}s (start +{:.1}s, end +{:.1}s from the start of verification)",
            ended.duration_since(*began).as_secs_f64(),
            at(*began),
            at(ended)
        );
        record(
            &ledger,
            clock,
            args,
            EventKind::Phase,
            Some((name, &v)),
            &note,
        )?;
    }
    record(
        &ledger,
        clock,
        args,
        EventKind::Phase,
        None,
        &format!("verify all took {:.1}s", at(verify_ended)),
    )?;
    let failed: Vec<(String, String)> = verified
        .iter()
        .filter_map(|(n, r)| r.as_ref().err().map(|why| (n.clone(), why.clone())))
        .collect();
    if !failed.is_empty() {
        return Err(PipelineError::VerifyFailed(failed));
    }
    for (n, from) in &carried {
        let v = version_of(n);
        record(
            &ledger,
            clock,
            args,
            EventKind::Verified,
            Some((n, &v)),
            &format!("carried over, not built again: {from}"),
        )?;
    }

    let ctx = RunContext {
        run_id: args.run_id.to_owned(),
        sha: args.sha.to_owned(),
    };
    let execute = args.opts.mode == Mode::Execute;
    if let Some(h) = args.hooks.filter(|_| execute) {
        h.before_crates(&ctx)
            .map_err(PipelineError::ArtifactsNotStaged)?;
    }
    let report = run(
        &prepared.plan,
        registry.as_mut(),
        clock,
        &ledger,
        &ctx,
        &args.opts,
    )?;
    let after_crates = match args.hooks.filter(|_| execute && report.is_success()) {
        Some(h) => h.after_crates(&ctx).err(),
        None => None,
    };

    let mut consumer_results = Vec::new();
    if args.opts.mode == Mode::Execute {
        for e in &args.exceptions {
            let visible = report
                .outcomes
                .iter()
                .any(|(n, o)| *n == e.krate && matches!(o, Outcome::Visible));
            if visible {
                let v = version_of(&e.krate);
                let r = consumer.check(&e.krate, &v);
                let detail = match &r {
                    Ok(()) => "consumer check passed".to_owned(),
                    Err(why) => format!("consumer check FAILED: {why}"),
                };
                record(
                    &ledger,
                    clock,
                    args,
                    EventKind::Verified,
                    Some((&e.krate, &v)),
                    &detail,
                )?;
                consumer_results.push((e.krate.clone(), r));
            }
        }
    }
    Ok(Summary {
        report,
        verified,
        consumer: consumer_results,
        plan: prepared.plan,
        warnings,
        after_crates,
    })
}

/// Ask the registry about every crate in the plan (no uploads, no ledger).
pub fn readback(prepared: &Prepared, registry: &mut dyn Registry) -> Vec<(String, Lookup)> {
    prepared
        .plan
        .order
        .iter()
        .map(|c| (c.name.clone(), registry.lookup(&c.name, &c.version)))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use crate::registry::fake::{FakeClock, FakeRegistry};

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// A crate manifest with complete publish metadata (the readme file is the caller's to write).
    fn manifest(name: &str, deps: &str) -> String {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.1\"\nedition = \"2021\"\ndescription = \"probe\"\nlicense = \"MIT\"\nrepository = \"https://example.invalid/probe\"\nreadme = \"README.md\"\nkeywords = [\"probe\"]\ncategories = [\"development-tools\"]\nrust-version = \"1.70\"\n{deps}\n"
        )
    }

    /// A repo whose `b` depends on `a` (so the plan is a, b); `bad_b` makes `b` build only from the tree.
    fn repo(p: &str, bad_b: bool) -> (tempfile::TempDir, String) {
        repo_with(p, bad_b, |_, manifest| manifest)
    }

    /// [`repo`], with each crate's manifest passed through `tweak(crate name, manifest)` first.
    fn repo_with(
        p: &str,
        bad_b: bool,
        tweak: impl Fn(&str, String) -> String,
    ) -> (tempfile::TempDir, String) {
        repo_full(p, bad_b, tweak, &[])
    }

    /// [`repo_with`], also committing `extra` files at `(path, text)` (for example `releaseant.toml`).
    fn repo_full(
        p: &str,
        bad_b: bool,
        tweak: impl Fn(&str, String) -> String,
        extra: &[(&str, &str)],
    ) -> (tempfile::TempDir, String) {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let (a, b) = (format!("{p}-a"), format!("{p}-b"));
        write(
            &r.join("Cargo.toml"),
            &format!("[workspace]\nresolver = \"2\"\nmembers = [\"{a}\", \"{b}\"]\n"),
        );
        write(&r.join(&a).join("Cargo.toml"), &tweak(&a, manifest(&a, "")));
        write(&r.join(&a).join("src/lib.rs"), "");
        write(&r.join(&a).join("README.md"), "probe");
        write(
            &r.join(&b).join("Cargo.toml"),
            &tweak(
                &b,
                manifest(
                    &b,
                    &format!("[dependencies]\n{a} = {{ path = \"../{a}\", version = \"0.0.1\" }}"),
                ),
            ),
        );
        write(&r.join(&b).join("README.md"), "probe");
        write(&r.join("outside.txt"), "outside the crate");
        for (path, text) in extra {
            write(&r.join(path), text);
        }
        write(
            &r.join(&b).join("src/lib.rs"),
            if bad_b {
                "pub const D: &str = include_str!(\"../../outside.txt\");\n"
            } else {
                ""
            },
        );
        git(r, &["init", "-q"]);
        git(r, &["add", "-A"]);
        git(r, &["commit", "-q", "-m", "one"]);
        let sha = git(r, &["rev-parse", "HEAD"]);
        (d, sha)
    }

    struct NoConsumer;
    impl ConsumerCheck for NoConsumer {
        fn check(&mut self, _: &str, _: &Version) -> Result<(), String> {
            panic!("no exceptions, so no consumer check")
        }
    }

    struct Scripted(Result<(), String>, Vec<String>);
    impl ConsumerCheck for Scripted {
        fn check(&mut self, name: &str, _: &Version) -> Result<(), String> {
            self.1.push(name.to_owned());
            self.0.clone()
        }
    }

    fn args<'a>(
        repo: &'a Path,
        sha: &'a str,
        ledger: &'a Path,
        work: &'a Path,
        mode: Mode,
        exceptions: Vec<Exception>,
    ) -> PublishArgs<'a> {
        PublishArgs {
            repo,
            sha,
            ledger,
            work,
            run_id: "t",
            opts: Options {
                mode,
                ..Options::default()
            },
            exceptions,
            excluded: vec![],
            only: vec![],
            require_metadata: BTreeSet::new(),
            on_warnings: None,
            on_progress: None,
            reuse_verified: None,
            check_rust_version: false,
            name_check: None,
            hooks: None,
        }
    }

    fn excluding<'a>(mut a: PublishArgs<'a>, krate: &str, reason: &str) -> PublishArgs<'a> {
        a.excluded.push(Exception {
            krate: krate.to_owned(),
            reason: reason.to_owned(),
        });
        a
    }

    fn pid() -> String {
        format!("zzrlpipe{}", std::process::id())
    }

    /// Records what the ledger held when each hook ran.
    struct Spy<'a> {
        ledger: &'a Path,
        seen: std::cell::RefCell<Vec<(&'static str, usize, usize)>>,
        fail_before: bool,
        fail_after: bool,
    }

    impl Spy<'_> {
        fn note(&self, step: &'static str) {
            let events = Ledger::open(self.ledger)
                .and_then(|l| l.read())
                .unwrap_or_default();
            let n = |k: EventKind| events.iter().filter(|e| e.event == k).count();
            self.seen
                .borrow_mut()
                .push((step, n(EventKind::UploadStarted), n(EventKind::Visible)));
        }
    }

    impl CrateStepHooks for Spy<'_> {
        fn before_crates(&self, _: &RunContext) -> Result<(), String> {
            self.note("before");
            if self.fail_before {
                Err("not staged".into())
            } else {
                Ok(())
            }
        }
        fn after_crates(&self, _: &RunContext) -> Result<(), String> {
            self.note("after");
            if self.fail_after {
                Err("not promoted".into())
            } else {
                Ok(())
            }
        }
    }

    /// What a spied publish did: its result, the calls the hooks saw, whether any upload started.
    type Spied = (
        Result<Summary, PipelineError>,
        Vec<(&'static str, usize, usize)>,
        bool,
    );

    fn spied(mode: Mode, fail_before: bool, fail_after: bool) -> Spied {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let spy = Spy {
            ledger: &ledger,
            seen: std::cell::RefCell::default(),
            fail_before,
            fail_after,
        };
        let mut a = args(repo.path(), &sha, &ledger, &work, mode, vec![]);
        a.hooks = Some(&spy);
        let r = publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        );
        let wrote_uploads = Ledger::open(&ledger)
            .and_then(|l| l.read())
            .unwrap_or_default()
            .iter()
            .any(|e| e.event == EventKind::UploadStarted);
        (r, spy.seen.into_inner(), wrote_uploads)
    }

    // Staging runs before the first upload and promotion after every crate is read back; a dry run
    // calls neither.
    #[test]
    fn hooks_run_before_the_first_upload_and_after_the_last_read_back() {
        let (r, seen, _) = spied(Mode::Execute, false, false);
        assert!(r.unwrap().is_success());
        assert_eq!(seen, [("before", 0, 0), ("after", 2, 2)], "{seen:?}");
        let (r, seen, uploaded) = spied(Mode::DryRun, false, false);
        assert!(r.unwrap().report.stopped.is_none());
        assert!(seen.is_empty() && !uploaded, "{seen:?}");
    }

    #[test]
    fn artifacts_that_are_not_staged_stop_the_publish_before_any_upload() {
        let (r, seen, uploaded) = spied(Mode::Execute, true, false);
        match r {
            Err(PipelineError::ArtifactsNotStaged(w)) => assert_eq!(w, "not staged"),
            other => panic!("expected ArtifactsNotStaged, got {other:?}"),
        }
        assert_eq!(seen, [("before", 0, 0)]);
        assert!(!uploaded, "no crate was uploaded");
    }

    #[test]
    fn images_that_are_not_promoted_make_the_publish_unsuccessful() {
        let (r, _, _) = spied(Mode::Execute, false, true);
        let s = r.unwrap();
        assert!(s.report.is_success(), "the crates themselves landed");
        assert_eq!(s.after_crates.as_deref(), Some("not promoted"));
        assert!(!s.is_success());
    }

    // Every ledger event of the run produced one progress line (compared by kind, not a bare
    // count), and the package/verify stages announced themselves; with no sink the run is unchanged.
    #[test]
    fn progress_lines_mirror_the_ledger_and_cover_package_and_verify() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> = std::rc::Rc::default();
        let l2 = std::rc::Rc::clone(&lines);
        let mut a = args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]);
        a.on_progress = Some(std::rc::Rc::new(move |l: &str| {
            l2.borrow_mut().push(l.to_owned());
        }));
        let s = publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert!(s.is_success(), "{s:?}");
        let got = lines.borrow().clone();
        let (an, bn) = (format!("{p}-a"), format!("{p}-b"));
        assert_eq!(got[0], "packaging 2 crates", "{got:?}");
        // A crate's pass is recorded as soon as it is built, so its "verified" line follows its
        // "verifying" line instead of all of them coming after the last build.
        assert_eq!(got[1], format!("verifying {an} (1 of 2)"));
        assert_eq!(got[2], format!("verified {an} 0.0.1"));
        assert_eq!(got[3], format!("verifying {bn} (2 of 2)"));
        let events = Ledger::open(&ledger).unwrap().read().unwrap();
        let from_ledger: Vec<String> = events
            .iter()
            .filter(|e| e.event != EventKind::Phase)
            .map(|e| crate::progress::describe(e, None))
            .collect();
        let tail: Vec<String> = got[1..]
            .iter()
            .filter(|l| !l.starts_with("verifying "))
            .map(|l| {
                // upload durations are the only part the ledger cannot reproduce
                l.split(" (").next().unwrap().to_owned()
            })
            .collect();
        let want: Vec<String> = from_ledger
            .iter()
            .map(|l| l.split(" (").next().unwrap().to_owned())
            .collect();
        assert_eq!(tail, want, "one line per ledger event, in order");
        assert!(got.iter().any(|l| l == &format!("uploading {an} 0.0.1")));
        assert!(
            got.iter()
                .any(|l| l == &format!("{bn} 0.0.1: read back, visible"))
        );
    }

    struct BrokenPipe;

    impl std::io::Write for BrokenPipe {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "reader gone"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "reader gone"))
        }
    }

    // A progress writer that cannot write must not change the publish: same result, same uploads.
    #[test]
    fn a_progress_writer_that_fails_does_not_change_the_publish() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let mut a = args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]);
        a.on_progress = Some(crate::progress::writer_sink(BrokenPipe));
        let s = publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert!(s.is_success(), "{s:?}");
        let kinds: Vec<_> = Ledger::open(&ledger)
            .unwrap()
            .read()
            .unwrap()
            .iter()
            .map(|e| e.event)
            .collect();
        assert!(kinds.contains(&EventKind::Finished) && kinds.contains(&EventKind::Visible));
        assert!(
            kinds.contains(&EventKind::Phase),
            "timing notes are written"
        );
    }

    #[test]
    fn publishes_in_dependency_order_from_the_archive_with_real_cargo() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let uploads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let u2 = std::rc::Rc::clone(&uploads);
        let s = publish(
            &Cargo::from_env(),
            &args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
            |_, _| {
                let mut r = FakeRegistry::new();
                r.on_upload = Some(Box::new(move |n, _| u2.borrow_mut().push(n.to_owned())));
                Box::new(r)
            },
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert!(s.is_success(), "{s:?}");
        assert_eq!(*uploads.borrow(), [format!("{p}-a"), format!("{p}-b")]);
        assert_eq!(s.verified.len(), 2);
    }

    // The verification gate: nothing is uploaded and the ledger has no upload event.
    #[test]
    fn a_crate_that_only_builds_from_the_tree_blocks_every_upload() {
        let p = pid();
        let (repo, sha) = repo(&p, true);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let err = publish(
            &Cargo::from_env(),
            &args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        match err {
            PipelineError::VerifyFailed(v) => assert_eq!(v[0].0, format!("{p}-b")),
            other => panic!("{other}"),
        }
        let text = fs::read_to_string(&ledger).unwrap();
        assert!(!text.contains("upload_started"), "{text}");
    }

    // A dependency outside the set that the registry lacks blocks everything before any write.
    #[test]
    fn unsatisfied_external_dependency_blocks_the_publish_before_any_write() {
        let p = pid();
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let a = format!("{p}-a");
        write(
            &r.join("Cargo.toml"),
            &format!(
                "[workspace]
resolver = \"2\"
members = [\"{a}\"]
"
            ),
        );
        write(
            &r.join(&a).join("Cargo.toml"),
            &manifest(
                &a,
                "[dependencies]
zzrl-not-yet-published = \"0.23.0\"",
            ),
        );
        write(&r.join(&a).join("src/lib.rs"), "");
        write(&r.join(&a).join("README.md"), "probe");
        git(r, &["init", "-q"]);
        git(r, &["add", "-A"]);
        git(r, &["commit", "-q", "-m", "one"]);
        let sha = git(r, &["rev-parse", "HEAD"]);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let err = publish(
            &Cargo::from_env(),
            &args(r, &sha, &ledger, &work, Mode::Execute, vec![]),
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        match err {
            PipelineError::MissingExternals(m) => {
                assert_eq!(m.len(), 1);
                assert_eq!(m[0].dependency, "zzrl-not-yet-published");
            }
            other => panic!("{other}"),
        }
        assert!(!ledger.exists(), "no ledger was created");
        assert!(!work.join("target").exists(), "nothing was packaged");
    }

    // The mutation that started ROADMAP R6: delete `description` from one crate of a set (and the licence
    // from another) and the whole run stops before anything is written, naming every problem. The
    // control is `publishes_in_dependency_order_from_the_archive_with_real_cargo`, the same fixture
    // untouched.
    #[test]
    fn missing_metadata_stops_the_run_before_anything_is_written_and_names_every_problem() {
        let p = pid();
        let (a, b) = (format!("{p}-a"), format!("{p}-b"));
        let (repo, sha) = repo_with(&p, false, |name, manifest| {
            if name.ends_with("-a") {
                manifest.replace("description = \"probe\"\n", "")
            } else {
                manifest.replace("license = \"MIT\"\n", "")
            }
        });
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let uploads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let u2 = std::rc::Rc::clone(&uploads);
        let err = publish(
            &Cargo::from_env(),
            &args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
            |_, _| {
                let mut r = FakeRegistry::new();
                r.on_upload = Some(Box::new(move |n, _| u2.borrow_mut().push(n.to_owned())));
                Box::new(r)
            },
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        let text = err.to_string();
        match err {
            PipelineError::Metadata(ps) => {
                let got: Vec<(&str, &str)> =
                    ps.iter().map(|p| (p.krate.as_str(), p.field)).collect();
                assert_eq!(got, [(a.as_str(), "description"), (b.as_str(), "license")]);
            }
            other => panic!("expected Metadata, got {other}"),
        }
        assert!(text.contains("nothing was uploaded"), "{text}");
        assert!(text.contains("description = "), "says what to add: {text}");
        assert!(uploads.borrow().is_empty());
        assert!(!ledger.exists(), "no ledger was created");
        assert!(!work.join("target").exists(), "nothing was packaged");
    }

    // The warnings reach the caller before the first build, not only in the summary at the end: the
    // callback sees the scratch `target` directory absent, and a run that fails afterwards (the unknown
    // exception crate) has still shown them.
    #[test]
    fn warnings_are_shown_before_anything_is_built() {
        let p = pid();
        let (repo, sha) = repo_with(&p, false, |_, manifest| {
            manifest.replace(
                "keywords = [\"probe\"]
",
                "",
            )
        });
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let seen = std::cell::RefCell::new(Vec::new());
        let show = |ws: &[Problem]| {
            seen.borrow_mut()
                .push((ws.len(), work.join("target").exists()))
        };
        let mut a = args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]);
        a.on_warnings = Some(&show);
        let s = publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert_eq!(*seen.borrow(), [(s.warnings.len(), false)]);
        assert!(s.warnings.len() >= 2, "the control: warnings exist");
    }

    // Quality fields the registry accepts without (here keywords and rust-version) are warnings: the run
    // goes ahead and the summary lists them. Required, the same crates stop the run before a ledger exists.
    #[test]
    fn missing_quality_fields_are_warnings_unless_required() {
        let p = pid();
        let (a, b) = (format!("{p}-a"), format!("{p}-b"));
        let (repo, sha) = repo_with(&p, false, |_, manifest| {
            manifest
                .replace("keywords = [\"probe\"]\n", "")
                .replace("rust-version = \"1.70\"\n", "")
        });
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let run = |ledger: &Path, work: &Path, require: &[&str]| {
            let mut a = args(repo.path(), &sha, ledger, work, Mode::DryRun, vec![]);
            a.require_metadata = require.iter().map(|s| (*s).to_owned()).collect();
            publish(
                &Cargo::from_env(),
                &a,
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
        };

        let s = run(&ledger, &work, &[]).unwrap();
        let got: Vec<(&str, &str)> = s
            .warnings
            .iter()
            .map(|w| (w.krate.as_str(), w.field))
            .collect();
        assert_eq!(
            got,
            [
                (a.as_str(), "keywords"),
                (a.as_str(), "rust-version"),
                (b.as_str(), "keywords"),
                (b.as_str(), "rust-version")
            ]
        );
        assert_eq!(s.report.outcomes.len(), 2, "both crates were planned");

        let (ledger2, work2) = (tmp.path().join("l2.jsonl"), tmp.path().join("w2"));
        match run(&ledger2, &work2, &["keywords"]) {
            Err(PipelineError::Metadata(ps)) => {
                let got: Vec<(&str, &str)> =
                    ps.iter().map(|p| (p.krate.as_str(), p.field)).collect();
                assert_eq!(got, [(a.as_str(), "keywords"), (b.as_str(), "keywords")]);
                assert!(ps[0].detail.contains("--require-metadata"), "{}", ps[0]);
            }
            other => panic!("expected Metadata, got {other:?}"),
        }
        assert!(!ledger2.exists(), "nothing was written");
    }

    /// A dry-run publish of `repo` at `sha` with `require` as the command line's `--require-metadata`.
    fn publish_dry(
        repo: &Path,
        sha: &str,
        ledger: &Path,
        work: &Path,
        require: &[&str],
    ) -> Result<Summary, PipelineError> {
        let mut a = args(repo, sha, ledger, work, Mode::DryRun, vec![]);
        a.require_metadata = require.iter().map(|s| (*s).to_owned()).collect();
        publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
    }

    fn problem_fields(err: PipelineError) -> (Vec<(String, &'static str)>, String) {
        let text = err.to_string();
        match err {
            PipelineError::Metadata(ps) => (
                ps.iter().map(|p| (p.krate.clone(), p.field)).collect(),
                text,
            ),
            other => panic!("expected Metadata, got {other}"),
        }
    }

    struct FixedOwners(std::collections::BTreeMap<String, Vec<crate::names::Owner>>);
    impl OwnerSource for FixedOwners {
        fn owners(&mut self, name: &str) -> Result<Vec<crate::names::Owner>, String> {
            self.0
                .get(name)
                .cloned()
                .ok_or_else(|| format!("no owners scripted for {name}"))
        }
    }

    fn owner(login: &str) -> crate::names::Owner {
        crate::names::Owner {
            kind: "user".into(),
            login: login.into(),
        }
    }

    /// A dry run with `--check-names`: crate `a` already exists on the registry (at another version)
    /// and is owned by `stranger`; crate `b` is a new name.
    fn publish_named(
        repo: &Path,
        sha: &str,
        tmp: &Path,
        a_name: &str,
        scripted: &str,
        ours: &[&str],
    ) -> Result<Summary, PipelineError> {
        let owners = std::cell::RefCell::new(FixedOwners(
            [(scripted.to_owned(), vec![owner("stranger")])].into(),
        ));
        let ledger = tmp.join("l.jsonl");
        let work = tmp.join("w");
        let mut a = args(repo, sha, &ledger, &work, Mode::DryRun, vec![]);
        a.name_check = Some(NameCheck {
            ours: ours.iter().map(|s| (*s).to_owned()).collect(),
            owners: &owners,
        });
        let name = a_name.to_owned();
        publish(
            &Cargo::from_env(),
            &a,
            move |_, _| {
                let mut r = FakeRegistry::new();
                r.published.insert((name, "0.0.0".into()), "ck".into());
                Box::new(r)
            },
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
    }

    // `publish --check-names`: a name held by someone else stops the run before the ledger is even
    // opened; the same run with that owner named as ours goes on (the control).
    #[test]
    fn check_names_refuses_a_taken_name_before_anything_is_written() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let a = format!("{p}-a");
        let err = publish_named(repo.path(), &sha, tmp.path(), &a, &a, &["me"]).unwrap_err();
        match &err {
            PipelineError::NamesRefused(v) => {
                assert_eq!(v.len(), 1, "{err}");
                assert_eq!(v[0].0, a);
                assert!(matches!(v[0].1, NameState::Taken(_)), "{err}");
            }
            other => panic!("expected NamesRefused, got {other}"),
        }
        assert!(
            !tmp.path().join("l.jsonl").exists(),
            "no ledger before the check passes"
        );

        let tmp2 = tempfile::tempdir().unwrap();
        let ok = publish_named(repo.path(), &sha, tmp2.path(), &a, &a, &["me", "Stranger"]);
        assert!(ok.is_ok(), "{:?}", ok.err());
        assert!(tmp2.path().join("l.jsonl").exists());
    }

    #[test]
    fn check_names_without_any_owner_named_is_an_error_not_a_pass() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let err =
            publish_named(repo.path(), &sha, tmp.path(), &format!("{p}-a"), "x", &[]).unwrap_err();
        assert!(matches!(err, PipelineError::NamesNoOwners), "{err}");
        assert!(!tmp.path().join("l.jsonl").exists());
    }

    // A crate whose owners cannot be read is not free and not ours: the run stops.
    #[test]
    fn check_names_stops_on_an_owners_lookup_that_failed() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let err = publish_named(
            repo.path(),
            &sha,
            tmp.path(),
            &format!("{p}-a"),
            "nobody",
            &["me"],
        )
        .unwrap_err();
        match &err {
            PipelineError::NamesRefused(v) => {
                assert!(matches!(v[0].1, NameState::Unknown(_)), "{err}");
            }
            other => panic!("expected NamesRefused, got {other}"),
        }
    }

    // The owners can be committed with the release instead of given on the command line.
    #[test]
    fn check_names_reads_the_owners_from_the_commits_releaseant_toml() {
        let p = pid();
        let (repo, sha) = repo_full(
            &p,
            false,
            |_, m| m,
            &[("releaseant.toml", "[names]\nowners = [\"stranger\"]\n")],
        );
        let tmp = tempfile::tempdir().unwrap();
        let a = format!("{p}-a");
        let ok = publish_named(repo.path(), &sha, tmp.path(), &a, &a, &[]);
        assert!(ok.is_ok(), "{:?}", ok.err());
    }

    /// A dry run of `repo` with `--check-rust-version` set or not.
    fn publish_msrv(
        repo: &Path,
        sha: &str,
        tmp: &Path,
        check: bool,
    ) -> Result<Summary, PipelineError> {
        let ledger = tmp.join("l.jsonl");
        let work = tmp.join("w");
        let mut a = args(repo, sha, &ledger, &work, Mode::DryRun, vec![]);
        a.check_rust_version = check;
        publish(
            &Cargo::from_env(),
            &a,
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
    }

    // `b` (rust-version 1.70) depends on `a`; here `a` declares 1.85. With the flag the run stops before
    // the ledger is opened; without it, and with versions that agree, it goes on (the controls).
    #[test]
    fn check_rust_version_refuses_a_set_member_that_needs_a_newer_rust() {
        let p = pid();
        let (bad, bad_sha) = repo_with(&p, false, |name, m| {
            if name.ends_with("-a") {
                m.replace("rust-version = \"1.70\"", "rust-version = \"1.85\"")
            } else {
                m
            }
        });
        let tmp = tempfile::tempdir().unwrap();
        let err = publish_msrv(bad.path(), &bad_sha, tmp.path(), true).unwrap_err();
        match &err {
            PipelineError::RustVersion(v) => {
                assert_eq!(v.len(), 1, "{err}");
                assert_eq!(v[0].dependent, format!("{p}-b"));
                assert_eq!(v[0].dependency, format!("{p}-a"));
            }
            other => panic!("expected RustVersion, got {other}"),
        }
        assert!(
            !tmp.path().join("l.jsonl").exists(),
            "nothing written before the check passes"
        );

        let tmp2 = tempfile::tempdir().unwrap();
        assert!(
            publish_msrv(bad.path(), &bad_sha, tmp2.path(), false).is_ok(),
            "off by default"
        );

        let (good, good_sha) = repo(&p, false);
        let tmp3 = tempfile::tempdir().unwrap();
        let ok = publish_msrv(good.path(), &good_sha, tmp3.path(), true);
        assert!(ok.is_ok(), "versions that agree pass: {:?}", ok.err());
    }

    // A `releaseant.toml` at the root of the commit makes chosen warnings errors, and the command line's
    // flag adds to it. The control is `missing_quality_fields_are_warnings_unless_required`: the same
    // crates without the file only warn.
    #[test]
    fn a_releaseant_toml_in_the_commit_makes_chosen_warnings_errors_and_the_flag_adds_to_it() {
        let p = pid();
        let (a, b) = (format!("{p}-a"), format!("{p}-b"));
        let (repo, sha) = repo_full(
            &p,
            false,
            |_, manifest| {
                manifest
                    .replace("keywords = [\"probe\"]\n", "")
                    .replace("rust-version = \"1.70\"\n", "")
            },
            &[("releaseant.toml", "[metadata]\nrequire = [\"keywords\"]\n")],
        );
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));

        let err = publish_dry(repo.path(), &sha, &ledger, &work, &[]).unwrap_err();
        let (fields, text) = problem_fields(err);
        assert_eq!(
            fields,
            [(a.clone(), "keywords"), (b.clone(), "keywords")],
            "keywords is required by the file; rust-version is still only a warning"
        );
        assert!(
            text.contains("releaseant.toml"),
            "says where it came from: {text}"
        );
        assert!(!ledger.exists(), "nothing was written");

        // The flag adds to the file, never replaces it.
        let (ledger2, work2) = (tmp.path().join("l2.jsonl"), tmp.path().join("w2"));
        let err = publish_dry(repo.path(), &sha, &ledger2, &work2, &["rust-version"]).unwrap_err();
        let (fields, _) = problem_fields(err);
        assert_eq!(
            fields,
            [
                (a.clone(), "keywords"),
                (a, "rust-version"),
                (b.clone(), "keywords"),
                (b, "rust-version")
            ]
        );
    }

    #[test]
    fn a_malformed_releaseant_toml_stops_the_run_before_anything_is_written() {
        let p = pid();
        let (repo, sha) = repo_full(
            &p,
            false,
            |_, manifest| manifest,
            &[("releaseant.toml", "[metadata]\nrequired = [\"readme\"]\n")],
        );
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        match publish_dry(repo.path(), &sha, &ledger, &work, &[]) {
            Err(PipelineError::Config(e)) => {
                assert!(e.to_string().starts_with("releaseant.toml:"), "{e}");
                assert!(e.to_string().contains("required"), "{e}");
            }
            other => panic!("expected Config, got {other:?}"),
        }
        assert!(!ledger.exists(), "no ledger was created");
        assert!(!work.join("target").exists(), "nothing was packaged");
    }

    // T10: an exception needs a reason, is recorded, and the consumer check decides the outcome.
    #[test]
    fn exceptions_need_a_reason_are_recorded_and_are_consumer_checked() {
        let p = pid();
        let (repo, sha) = repo(&p, true);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let b = format!("{p}-b");
        let go = |reason: &str, consumer: &mut dyn ConsumerCheck| {
            publish(
                &Cargo::from_env(),
                &args(
                    repo.path(),
                    &sha,
                    &ledger,
                    &work,
                    Mode::Execute,
                    vec![Exception {
                        krate: b.clone(),
                        reason: reason.to_owned(),
                    }],
                ),
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                consumer,
            )
        };
        assert!(matches!(
            go("  ", &mut NoConsumer),
            Err(PipelineError::ExceptionWithoutReason(_))
        ));
        let _ = fs::remove_dir_all(&work);

        // With a reason, the tree-only crate is allowed through (that is what an exception is) ...
        let mut ok = Scripted(Ok(()), vec![]);
        let s = go("needs the full CUDA environment", &mut ok).unwrap();
        assert!(s.is_success(), "{s:?}");
        assert_eq!(ok.1, std::slice::from_ref(&b));
        let text = fs::read_to_string(&ledger).unwrap();
        assert!(text.contains("verification skipped: needs the full CUDA environment"));

        // ... and a failing consumer check makes the whole publish unsuccessful.
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_file(&ledger);
        let mut bad = Scripted(Err("does not build for a consumer".into()), vec![]);
        let s = go("needs the full CUDA environment", &mut bad).unwrap();
        assert!(s.report.is_success(), "the upload itself went fine");
        assert!(!s.is_success(), "but the consumer check failed");
    }

    #[test]
    fn exception_for_a_crate_not_in_the_plan_is_refused() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let err = publish(
            &Cargo::from_env(),
            &args(
                repo.path(),
                &sha,
                &ledger,
                &work,
                Mode::DryRun,
                vec![Exception {
                    krate: "nope".into(),
                    reason: "x".into(),
                }],
            ),
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        assert!(matches!(err, PipelineError::ExceptionForUnknownCrate(_)));
    }

    // An exclusion leaves the crate out of the whole run (nothing packaged, verified or uploaded for
    // it) and the ledger says who was left out and why. The first publish test is the negative control:
    // without the exclusion both crates go up.
    #[test]
    fn an_excluded_crate_is_left_out_and_the_ledger_records_why() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let uploads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let u2 = std::rc::Rc::clone(&uploads);
        let b = format!("{p}-b");
        let s = publish(
            &Cargo::from_env(),
            &excluding(
                args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
                &b,
                "waits for the fuel release",
            ),
            |_, _| {
                let mut r = FakeRegistry::new();
                r.on_upload = Some(Box::new(move |n, _| u2.borrow_mut().push(n.to_owned())));
                Box::new(r)
            },
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert!(s.is_success(), "{s:?}");
        assert_eq!(*uploads.borrow(), [format!("{p}-a")]);
        assert_eq!(s.verified.len(), 1, "the excluded crate is not verified");
        assert!(s.report.outcomes.iter().all(|(n, _)| *n != b));
        let text = fs::read_to_string(&ledger).unwrap();
        assert!(
            text.contains("excluded from this run: waits for the fuel release"),
            "{text}"
        );
        assert!(text.contains(&b));
    }

    #[test]
    fn an_exclusion_needs_a_reason_and_a_crate_in_the_plan() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let go = |krate: &str, reason: &str| {
            publish(
                &Cargo::from_env(),
                &excluding(
                    args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]),
                    krate,
                    reason,
                ),
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
            .unwrap_err()
        };
        assert!(matches!(
            go(&format!("{p}-b"), "  "),
            PipelineError::ExclusionWithoutReason(_)
        ));
        assert!(matches!(
            go("nope", "x"),
            PipelineError::ExclusionForUnknownCrate(_)
        ));
        assert!(!ledger.exists(), "refused before anything was written");
    }

    // Excluding a crate that another planned crate needs does not make it go away: the dependent
    // still needs it on the registry, and the run stops before writing or building if it is not.
    #[test]
    fn excluding_a_dependency_that_is_not_on_the_registry_stops_the_run() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let err = publish(
            &Cargo::from_env(),
            &excluding(
                args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
                &format!("{p}-a"),
                "held back",
            ),
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        assert!(matches!(err, PipelineError::MissingExternals(_)), "{err}");
        assert!(!ledger.exists());
    }

    fn only<'a>(mut a: PublishArgs<'a>, names: &[&str]) -> PublishArgs<'a> {
        a.only = names.iter().map(|n| (*n).to_owned()).collect();
        a
    }

    // `--only` runs exactly the named crates; the others are recorded as left out with the flag's
    // reason. Control: without it both crates go up (publishes_in_dependency_order...).
    #[test]
    fn only_runs_the_named_crates_and_records_the_rest_as_not_selected() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let uploads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let u2 = std::rc::Rc::clone(&uploads);
        let (an, bn) = (format!("{p}-a"), format!("{p}-b"));
        let s = publish(
            &Cargo::from_env(),
            &only(
                args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
                &[&an],
            ),
            |_, _| {
                let mut r = FakeRegistry::new();
                r.on_upload = Some(Box::new(move |n, _| u2.borrow_mut().push(n.to_owned())));
                Box::new(r)
            },
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap();
        assert!(s.is_success(), "{s:?}");
        assert_eq!(*uploads.borrow(), std::slice::from_ref(&an));
        assert_eq!(
            s.verified.len(),
            1,
            "the crate not selected is not verified"
        );
        let events = Ledger::open(&ledger).unwrap().read().unwrap();
        let left_out: Vec<_> = events
            .iter()
            .filter(|e| e.event == EventKind::Exception)
            .collect();
        assert_eq!(left_out.len(), 1, "{events:?}");
        assert_eq!(left_out[0].crate_name.as_deref(), Some(bn.as_str()));
        assert_eq!(
            left_out[0].detail,
            format!("excluded from this run: {NOT_SELECTED}")
        );
    }

    // The crate named needs a crate that was not selected and is not on the registry: stops before
    // anything is written (the same check as for --exclude).
    #[test]
    fn only_a_dependent_without_its_dependency_on_the_registry_stops_the_run() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let err = publish(
            &Cargo::from_env(),
            &only(
                args(repo.path(), &sha, &ledger, &work, Mode::Execute, vec![]),
                &[&format!("{p}-b")],
            ),
            |_, _| Box::new(FakeRegistry::new()),
            &mut FakeClock::default(),
            &mut NoConsumer,
        )
        .unwrap_err();
        assert!(matches!(err, PipelineError::MissingExternals(_)), "{err}");
        assert!(!ledger.exists());
    }

    #[test]
    fn only_refuses_an_unknown_crate_and_a_combination_with_exclusions() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
        let go = |a: PublishArgs<'_>| {
            publish(
                &Cargo::from_env(),
                &a,
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
            .unwrap_err()
        };
        let base = || args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]);
        assert!(matches!(
            go(only(base(), &["nope"])),
            PipelineError::OnlyForUnknownCrate(_)
        ));
        assert!(matches!(
            go(only(
                excluding(base(), &format!("{p}-b"), "x"),
                &[&format!("{p}-a")]
            )),
            PipelineError::OnlyWithExclusions
        ));
        assert!(!ledger.exists(), "refused before anything was written");
    }

    // A lookup that fails reads as unknown, never as "not on registry".
    #[test]
    fn plan_registry_states_are_distinct_and_a_failed_lookup_is_unknown() {
        let present = Lookup::Present {
            checksum: "x".into(),
        };
        let (a, b, c) = (
            describe_state(&present),
            describe_state(&Lookup::Absent),
            describe_state(&Lookup::Unknown("timeout".into())),
        );
        assert_eq!(
            [a.as_str(), b.as_str(), c.as_str()],
            [
                "on registry",
                "not on registry",
                "registry unknown: timeout"
            ]
        );
    }

    // Real consumer check against a crate that is on crates.io (needs network).
    #[test]
    fn cargo_add_check_passes_for_a_published_crate_and_fails_for_a_missing_version() {
        let tmp = tempfile::tempdir().unwrap();
        let mut c = CargoAddCheck {
            cargo: Cargo::from_env(),
            scratch: tmp.path().to_path_buf(),
        };
        assert_eq!(c.check("semver", &"1.0.0".parse().unwrap()), Ok(()));
        assert!(c.check("semver", &"99.0.0".parse().unwrap()).is_err());
    }

    /// Verification events and `cargo check` timing notes of the run named `run`.
    fn verification_of(ledger: &Path, run: &str) -> (Vec<Event>, usize) {
        let events = Ledger::open(ledger).unwrap().read().unwrap();
        let checks = events
            .iter()
            .filter(|e| e.run == run && e.detail.starts_with("verify (cargo check) took"))
            .count();
        let verified = events
            .into_iter()
            .filter(|e| e.run == run && e.event == EventKind::Verified)
            .collect();
        (verified, checks)
    }

    // A resume must not repeat the verification (105 minutes for Fuel): the second run, at the same
    // commit, builds nothing and says in the ledger where each verification is carried over from.
    // The control is the same second run with carrying over off: it builds both crates again.
    #[test]
    fn a_verification_already_in_the_ledger_is_carried_over_not_repeated() {
        let p = pid();
        let (repo, sha) = repo(&p, false);
        let tmp = tempfile::tempdir().unwrap();
        let ledger = tmp.path().join("l.jsonl");
        let go = |run_id: &'static str, reuse: Option<Duration>| {
            let work = tmp.path().join(run_id);
            let mut a = args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]);
            a.run_id = run_id;
            a.reuse_verified = reuse;
            publish(
                &Cargo::from_env(),
                &a,
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
            .unwrap()
        };
        let twelve_hours = Some(Duration::from_secs(12 * 3600));
        go("first", twelve_hours);
        let (v1, checks1) = verification_of(&ledger, "first");
        assert_eq!((v1.len(), checks1), (2, 2), "the first run builds both");
        assert!(v1.iter().all(|e| e.detail.is_empty()));

        go("second", twelve_hours);
        let (v2, checks2) = verification_of(&ledger, "second");
        assert_eq!(checks2, 0, "nothing was built again");
        assert_eq!(v2.len(), 2, "both are still recorded as verified");
        assert!(
            v2.iter().all(|e| e
                .detail
                .starts_with("carried over, not built again: run first at ")),
            "{v2:?}"
        );

        // Control: with carrying over off the same run builds both again.
        go("third", None);
        let (v3, checks3) = verification_of(&ledger, "third");
        assert_eq!((v3.len(), checks3), (2, 2));
        assert!(v3.iter().all(|e| e.detail.is_empty()));

        // so a zero window keeps it and only a ledger event from the future or the past is refused).
        go("fourth", Some(Duration::ZERO));
        let (_, checks4) = verification_of(&ledger, "fourth");
        assert_eq!(
            checks4, 0,
            "an event at exactly now is inside a zero window"
        );
    }

    // A set that fails part-way keeps the passes it had: the crate that built is recorded as verified at
    // once and the one that did not is not, so a retry at the same commit carries the pass over and builds
    // only the failure again (a failure at crate 40 of 43 used to lose the 39). The control is the same
    // retry with carrying over off: it builds both again.
    #[test]
    fn a_crate_that_passed_is_kept_when_another_in_the_set_fails() {
        let p = pid();
        let (a_name, b_name) = (format!("{p}-a"), format!("{p}-b"));
        let (repo, sha) = repo(&p, true);
        let tmp = tempfile::tempdir().unwrap();
        let ledger = tmp.path().join("l.jsonl");
        let go = |run_id: &'static str, reuse: Option<Duration>| {
            let work = tmp.path().join(run_id);
            let mut a = args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]);
            a.run_id = run_id;
            a.reuse_verified = reuse;
            let err = publish(
                &Cargo::from_env(),
                &a,
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
            .unwrap_err();
            match err {
                PipelineError::VerifyFailed(v) => {
                    assert_eq!(v.len(), 1, "{v:?}");
                    assert_eq!(v[0].0, b_name);
                }
                other => panic!("{other}"),
            }
        };
        let twelve_hours = Some(Duration::from_secs(12 * 3600));

        go("first", twelve_hours);
        let (v1, checks1) = verification_of(&ledger, "first");
        assert_eq!(checks1, 2, "both were built");
        let names: Vec<_> = v1.iter().map(|e| e.crate_name.clone().unwrap()).collect();
        assert_eq!(
            names,
            std::slice::from_ref(&a_name),
            "only the crate that passed is verified"
        );
        assert!(v1[0].detail.is_empty());

        go("second", twelve_hours);
        let (v2, checks2) = verification_of(&ledger, "second");
        assert_eq!(checks2, 1, "only the crate that failed is built again");
        assert!(v2.is_empty(), "nothing new passed: {v2:?}");

        // Control: with carrying over off the same retry builds both again and records the pass again.
        go("third", None);
        let (v3, checks3) = verification_of(&ledger, "third");
        assert_eq!(checks3, 2);
        assert_eq!(v3.len(), 1);
        assert_eq!(v3[0].crate_name.as_deref(), Some(a_name.as_str()));
    }

    // Only a verification of the same commit that is recent enough is carried over: another commit's, or
    // one older than the window, is built again. The last row is the control that the seeded event counts.
    #[test]
    fn only_a_recent_verification_of_the_same_commit_is_carried_over() {
        let other = "0123456789abcdef0123456789abcdef01234567";
        // (seeded event's commit is this repo's: yes/no, its time, window in hours, crates built)
        for (same_commit, ts, hours, built) in [
            (false, "2026-10-24T00:00:00Z", 12, 2),
            (true, "2026-10-23T00:00:00Z", 12, 2),
            (true, "2026-10-24T01:00:00Z", 12, 2),
            (true, "2026-10-23T00:00:00Z", 48, 0),
            (true, "2026-10-24T00:00:00Z", 12, 0),
        ] {
            let p = pid();
            let (repo, sha) = repo(&p, false);
            let tmp = tempfile::tempdir().unwrap();
            let (ledger, work) = (tmp.path().join("l.jsonl"), tmp.path().join("w"));
            let l = Ledger::open(&ledger).unwrap();
            for name in [format!("{p}-a"), format!("{p}-b")] {
                l.append(&Event {
                    ts: ts.into(),
                    run: "old".into(),
                    sha: if same_commit {
                        sha.clone()
                    } else {
                        other.into()
                    },
                    crate_name: Some(name),
                    version: Some("0.0.1".into()),
                    event: EventKind::Verified,
                    detail: String::new(),
                })
                .unwrap();
            }
            let mut a = args(repo.path(), &sha, &ledger, &work, Mode::DryRun, vec![]);
            a.reuse_verified = Some(Duration::from_secs(hours * 3600));
            publish(
                &Cargo::from_env(),
                &a,
                |_, _| Box::new(FakeRegistry::new()),
                &mut FakeClock::default(),
                &mut NoConsumer,
            )
            .unwrap();
            let (_, checks) = verification_of(&ledger, "t");
            assert_eq!(
                checks, built,
                "same_commit={same_commit} ts={ts} window={hours}h"
            );
        }
    }
}
