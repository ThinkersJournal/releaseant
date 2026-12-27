//! A whole `publish` through the real binary with no network and nothing real to upload to:
//! `$CARGO` is a fake whose `publish` only packages the crate and records it (tests/support/fake_cargo.rs),
//! the crates index is a loopback stub (`$RELEASEANT_INDEX_URL`), `origin` is a bare repository on disk and
//! `$GH` is a fake forge when a commit declares artifacts. CARGO_HOME is empty and no token is set.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "support/fake_cargo.rs"]
mod fake_cargo_support;
#[path = "support/fake_gh.rs"]
mod fake_gh_support;

use fake_cargo_support::{fake_cargo, index_stub};
use sha2::{Digest, Sha256};

const BODY: &[u8] = b"fixture installer bytes";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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

struct World {
    _dir: tempfile::TempDir,
    repo: PathBuf,
    origin: PathBuf,
    fake: PathBuf,
    cargo: PathBuf,
    gh: PathBuf,
    art: PathBuf,
    index: String,
    sha: String,
}

/// A committed workspace of `(name, rust-version, path deps)` crates pushed to a bare `origin`;
/// `artifacts` is the commit's `releaseant.toml` text.
fn world(crates: &[(&str, Option<&str>, &[&str])], artifacts: Option<&str>) -> World {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("zz-e2e-proj");
    let origin = dir.path().join("origin.git");
    let fake = dir.path().join("fake");
    let art = dir.path().join("artifacts");
    for d in [&repo, &origin, &fake, &art] {
        fs::create_dir_all(d).unwrap();
    }
    git(&origin, &["init", "-q", "--bare", "-b", "main"]);
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "t"]);
    git(&repo, &["config", "user.email", "t@example.invalid"]);
    let list: Vec<String> = crates.iter().map(|c| format!("\"{}\"", c.0)).collect();
    fs::write(
        repo.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            list.join(", ")
        ),
    )
    .unwrap();
    for (name, rv, deps) in crates {
        let d = repo.join(name);
        fs::create_dir_all(d.join("src")).unwrap();
        let rv = rv
            .map(|v| format!("rust-version = \"{v}\"\n"))
            .unwrap_or_default();
        let dep_lines: String = deps
            .iter()
            .map(|x| format!("{x} = {{ path = \"../{x}\", version = \"0.1.0\" }}\n"))
            .collect();
        fs::write(
            d.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\nrepository = \"https://github.com/o/n\"\n{rv}\n[dependencies]\n{dep_lines}"
            ),
        )
        .unwrap();
        fs::write(d.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    }
    if let Some(t) = artifacts {
        fs::write(repo.join("releaseant.toml"), t).unwrap();
    }
    fs::write(art.join("x.msi"), BODY).unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture"]);
    git(
        &repo,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    git(&repo, &["push", "-q", "origin", "main"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    let cargo = fake_cargo(&fake);
    let gh = fake_gh_support::fake_gh(&fake);
    let index = index_stub(&fake);
    World {
        _dir: dir,
        repo,
        origin,
        fake,
        cargo,
        gh,
        art,
        index,
        sha,
    }
}

fn one() -> World {
    world(&[("zze2e-one", None, &[])], None)
}

fn artifact_toml() -> String {
    let mut hex = String::new();
    for b in Sha256::digest(BODY) {
        use std::fmt::Write as _;
        write!(hex, "{b:02x}").unwrap();
    }
    format!(
        "[[artifact]]\nname = \"x.msi\"\nkind = \"file\"\npath = \"x.msi\"\nsha256 = \"{hex}\"\ntarget = \"github-release\"\n"
    )
}

fn releaseant(w: &World, args: &[&str]) -> Output {
    let home = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .env("CARGO", &w.cargo)
        .env(
            "REAL_CARGO",
            std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()),
        )
        .env("FAKE_DIR", &w.fake)
        .env("GH", &w.gh)
        .env("FAKE_GH_DIR", &w.fake)
        .env("RELEASEANT_INDEX_URL", &w.index)
        .env("CARGO_HOME", home.path())
        .env_remove("CARGO_REGISTRY_TOKEN")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
        .arg(args[0])
        .arg("--repo")
        .arg(&w.repo)
        .args(["--sha", &w.sha])
        .args(&args[1..])
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn publishes(w: &World) -> Vec<String> {
    fs::read_to_string(w.fake.join("calls.txt"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn tags_on_origin(w: &World) -> String {
    git(&w.origin, &["tag", "--list"])
}

fn ledger(w: &World) -> String {
    fs::read_to_string(w.repo.join(".releaseant/ledger.jsonl")).unwrap_or_default()
}

fn forge_state(w: &World) -> String {
    fs::read_to_string(w.fake.join("state.json")).unwrap_or_default()
}

#[test]
fn a_dry_run_publishes_nothing_and_says_so() {
    let w = one();
    let o = releaseant(&w, &["publish"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(t.contains("dry run: nothing was uploaded"), "{t}");
    assert!(publishes(&w).is_empty(), "{:?}", publishes(&w));
}

#[test]
fn an_executed_publish_runs_cargo_publish_once_and_reads_the_crate_back() {
    let w = one();
    let o = releaseant(&w, &["publish", "--execute"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(!t.contains("dry run"), "{t}");
    let calls = publishes(&w);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("-p zze2e-one@0.1.0"), "{calls:?}");
    assert!(ledger(&w).contains("\"visible\""), "{}", ledger(&w));
}

#[test]
fn a_failed_publish_is_not_a_success_and_is_not_tagged() {
    let w = one();
    fs::write(w.fake.join("fail"), "").unwrap();
    let o = releaseant(&w, &["publish", "--execute", "--tag"]);
    let t = text(&o);
    assert_ne!(o.status.code(), Some(0), "{t}");
    assert!(t.contains("not tagged: the run did not finish"), "{t}");
    assert_eq!(tags_on_origin(&w), "", "no tag after a failed publish");
}

#[test]
fn a_tagged_release_pushes_the_annotated_project_tag_once_and_records_it() {
    let w = one();
    let o = releaseant(&w, &["publish", "--execute", "--tag"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert_eq!(tags_on_origin(&w), "v0.1.0", "{t}");
    let message = git(
        &w.origin,
        &["for-each-ref", "refs/tags/v0.1.0", "--format=%(contents)"],
    );
    assert!(
        message.contains("zz-e2e-proj"),
        "the tag message names the project: {message:?}"
    );
    assert_eq!(
        ledger(&w).matches("\"tagged\"").count(),
        1,
        "{}",
        ledger(&w)
    );

    let again = releaseant(&w, &["publish", "--execute", "--tag"]);
    let t2 = text(&again);
    assert_eq!(again.status.code(), Some(0), "{t2}");
    assert!(t2.contains("already tagged v0.1.0"), "{t2}");
    assert_eq!(
        ledger(&w).matches("\"tagged\"").count(),
        1,
        "an existing tag is not recorded again: {}",
        ledger(&w)
    );
}

#[test]
fn a_dry_run_with_tag_creates_no_tag() {
    let w = one();
    let o = releaseant(&w, &["publish", "--tag"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(tags_on_origin(&w), "");
}

#[test]
fn a_partial_run_tags_each_selected_crate_by_its_own_name() {
    let w = one();
    let o = releaseant(
        &w,
        &["publish", "--execute", "--only", "zze2e-one", "--tag"],
    );
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert_eq!(tags_on_origin(&w), "zze2e-one-v0.1.0", "{t}");
    let l = ledger(&w);
    assert_eq!(l.matches("\"tagged\"").count(), 1, "{l}");
    assert!(
        l.lines()
            .any(|x| x.contains("\"tagged\"") && x.contains("\"crate\":\"zze2e-one\"")),
        "the tag is recorded against its crate: {l}"
    );
}

#[test]
fn only_publishes_the_named_crate_and_leaves_the_rest_of_the_plan_alone() {
    let w = world(&[("zze2e-a", None, &[]), ("zze2e-b", None, &[])], None);
    let o = releaseant(&w, &["publish", "--execute", "--only", "zze2e-a"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let calls = publishes(&w);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("-p zze2e-a@0.1.0"), "{calls:?}");
    assert!(
        ledger(&w).contains("not selected by --only"),
        "the left-out crate is recorded: {}",
        ledger(&w)
    )
}

#[test]
fn check_names_needs_to_be_told_whose_crates_are_ours_and_owner_tells_it() {
    let w = one();
    let say = "say whose crates are ours";
    let without = text(&releaseant(&w, &["publish", "--check-names"]));
    assert!(without.contains(say), "{without}");
    let with = text(&releaseant(
        &w,
        &["publish", "--check-names", "--owner", "zz-e2e-nobody"],
    ));
    assert!(
        !with.contains(say),
        "--owner names whose crates are ours: {with}"
    );
}

#[test]
fn require_metadata_turns_a_missing_field_from_a_warning_into_a_refusal() {
    let w = one();
    let plain = releaseant(&w, &["publish"]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain));
    let o = releaseant(&w, &["publish", "--require-metadata", "keywords"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(2), "{t}");
    assert!(t.contains("keywords"), "the missing field is named: {t}");
    assert!(publishes(&w).is_empty(), "nothing was uploaded: {t}");
}

#[test]
fn a_rust_version_conflict_exits_4() {
    let w = world(
        &[
            ("zze2e-a", Some("1.70"), &["zze2e-b"]),
            ("zze2e-b", Some("1.80"), &[]),
        ],
        None,
    );
    let o = releaseant(&w, &["publish", "--check-rust-version"]);
    assert_eq!(o.status.code(), Some(4), "{}", text(&o));
    assert!(publishes(&w).is_empty());
}

#[test]
fn declared_images_need_crane_and_a_file_artifact_alone_does_not() {
    let file_only = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .env("CRANE", "/nonexistent/crane")
        .env("RELEASEANT_INDEX_URL", &file_only.index)
        .args(["plan", "--check-externals", "--repo"])
        .arg(&file_only.repo)
        .args(["--sha", &file_only.sha])
        .output()
        .unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(!t.contains("crane"), "{t}");

    let toml = format!(
        "{}\n[[artifact]]\nname = \"img\"\nkind = \"image\"\nsource = \"dir:dist/i-oci\"\nsums = \"dist/SHA256SUMS\"\ntarget = \"docker.io/thinkersjournal/demo\"\ntags = [\"0.1.0\"]\nplatforms = [\"linux/amd64\"]\n",
        artifact_toml()
    );
    let with_image = world(&[("zze2e-one", None, &[])], Some(&toml));
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .env("CRANE", "/nonexistent/crane")
        .env("RELEASEANT_INDEX_URL", &with_image.index)
        .args(["plan", "--check-externals", "--repo"])
        .arg(&with_image.repo)
        .args(["--sha", &with_image.sha])
        .output()
        .unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("MISSING EXTERNAL: crane"), "{t}");
}

fn mixed(w: &World, extra: &[&str]) -> Output {
    let art = w.art.to_string_lossy().into_owned();
    let mut args = vec!["publish", "--artifacts-dir", &art];
    args.extend_from_slice(extra);
    releaseant(w, &args)
}

#[test]
fn a_mixed_dry_run_needs_no_tag_flag_and_touches_no_forge() {
    let w = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    let o = mixed(&w, &[]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert_eq!(
        forge_state(&w),
        "",
        "a dry run asks the forge for nothing: {t}"
    );
    assert!(publishes(&w).is_empty());
}

#[test]
fn tag_version_names_the_release_the_artifacts_go_to() {
    let w = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    let want = "artifacts go to GitHub release v9.9.9 of";
    let with_crates = text(&mixed(&w, &["--tag-version", "9.9.9"]));
    assert!(with_crates.contains(want), "{with_crates}");
    let art = w.art.to_string_lossy().into_owned();
    let alone = text(&releaseant(
        &w,
        &[
            "publish",
            "--artifacts-only",
            "--artifacts-dir",
            &art,
            "--tag-version",
            "9.9.9",
        ],
    ));
    assert!(alone.contains(want), "{alone}");
}

#[test]
fn crates_only_publishes_the_crates_and_stages_no_artifact_and_touches_no_forge() {
    let w = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    let o = mixed(&w, &["--execute", "--crates-only"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let calls = publishes(&w);
    assert_eq!(calls.len(), 1, "the crate went up once: {calls:?}");
    assert!(calls[0].contains("-p zze2e-one@0.1.0"), "{calls:?}");
    assert_eq!(
        forge_state(&w),
        "",
        "--crates-only stages no artifact and asks the forge for nothing: {t}"
    );
    assert_eq!(tags_on_origin(&w), "", "no project tag without --tag: {t}");
}

#[test]
fn a_mixed_release_publishes_the_draft_only_after_the_crates_and_the_tag() {
    let w = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    let o = mixed(&w, &["--execute", "--tag"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert_eq!(tags_on_origin(&w), "v0.1.0", "{t}");
    assert!(
        forge_state(&w).contains("\"draft\": false"),
        "the release is public: {}",
        forge_state(&w)
    );
}

#[test]
fn a_mixed_release_whose_crate_failed_stays_a_draft() {
    let w = world(&[("zze2e-one", None, &[])], Some(&artifact_toml()));
    fs::write(w.fake.join("fail"), "").unwrap();
    let o = mixed(&w, &["--execute", "--tag"]);
    let t = text(&o);
    assert_ne!(o.status.code(), Some(0), "{t}");
    let s = forge_state(&w);
    assert!(s.contains("x.msi"), "the asset was staged first: {s}");
    assert!(s.contains("\"draft\": true"), "still a draft: {s}");
    assert_eq!(tags_on_origin(&w), "");
}

#[test]
fn a_run_removes_its_scratch_directory_unless_told_to_keep_it() {
    let w = one();
    let scratch = |extra: &[&str]| {
        let tmp = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_releaseant"))
            .env("CARGO", &w.cargo)
            .env(
                "REAL_CARGO",
                std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()),
            )
            .env("FAKE_DIR", &w.fake)
            .env("RELEASEANT_INDEX_URL", &w.index)
            .env("CARGO_HOME", home.path())
            .env("TEMP", tmp.path())
            .env("TMP", tmp.path())
            .env("TMPDIR", tmp.path())
            .arg("publish")
            .arg("--repo")
            .arg(&w.repo)
            .args(["--sha", &w.sha])
            .args(extra)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        fs::read_dir(tmp.path()).unwrap().count()
    };
    assert_eq!(scratch(&[]), 0, "nothing left behind");
    assert!(
        scratch(&["--keep"]) > 0,
        "--keep leaves the scratch directory"
    );
}

#[test]
fn a_recent_verification_is_carried_over_unless_the_window_is_zero() {
    let w = one();
    let first = releaseant(&w, &["publish"]);
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    let again = releaseant(&w, &["publish"]);
    let t = text(&again);
    assert_eq!(again.status.code(), Some(0), "{t}");
    assert!(
        t.contains("verification carried over from the ledger for 1 of 1 crates"),
        "the default window is 12 hours: {t}"
    );

    let zero = releaseant(&w, &["publish", "--reuse-verified-hours", "0"]);
    assert!(
        !text(&zero).contains("carried over"),
        "0 verifies everything every time: {}",
        text(&zero)
    );
}

#[test]
fn a_tag_that_cannot_be_pushed_is_a_failure_that_says_the_crates_are_published() {
    for only in [false, true] {
        let w = one();
        git(&w.repo, &["remote", "remove", "origin"]);
        let mut args = vec!["publish", "--execute", "--allow-not-tip", "--tag"];
        if only {
            args.extend(["--only", "zze2e-one"]);
        }
        let o = releaseant(&w, &args);
        let t = text(&o);
        assert_ne!(o.status.code(), Some(0), "only={only}: {t}");
        assert!(t.contains("PUBLISHED but not tagged"), "only={only}: {t}");
        assert_eq!(publishes(&w).len(), 1, "the crate itself was published");

        let dry = releaseant(
            &w,
            &["publish", "--allow-not-tip", "--tag"]
                .iter()
                .copied()
                .chain(if only {
                    vec!["--only", "zze2e-one"]
                } else {
                    vec![]
                })
                .collect::<Vec<_>>(),
        );
        let t = text(&dry);
        assert!(
            !t.contains("PUBLISHED but"),
            "a dry run has published nothing, so it does not say so: {t}"
        );
    }
}

#[test]
fn plan_checks_refuse_with_the_documented_exit_codes() {
    let w = world(
        &[
            ("zze2e-a", Some("1.70"), &["zze2e-b"]),
            ("zze2e-b", Some("1.80"), &[]),
        ],
        None,
    );
    let plain = releaseant(&w, &["plan"]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain));

    let rv = releaseant(&w, &["plan", "--check-rust-version"]);
    let t = text(&rv);
    assert_eq!(rv.status.code(), Some(4), "{t}");
    assert!(t.contains("1 dependency need(s) a newer Rust"), "{t}");

    let names = releaseant(&w, &["plan", "--check-names"]);
    let t = text(&names);
    assert_eq!(names.status.code(), Some(2), "{t}");
    assert!(t.contains("say whose crates are ours"), "{t}");
}

// README: `--retries N` runs again after a run that did not confirm; `--retry-pause` is the wait between
// runs in seconds. Through the real command: a publish that always fails is run 1 + N times, and the run
// says it waits the given number of seconds before the next one. (The loop sleeps exactly that long: the
// unit test in `retry.rs` pins the sleep against the policy; this one pins the flags into the policy.
// Elapsed time is not asserted, because a loaded machine makes it vary by more than a short pause.)
#[test]
fn max_wait_is_the_most_seconds_a_rate_limit_may_make_the_run_wait() {
    let w = one();
    fs::write(w.fake.join("rate-limit-once"), "").unwrap();
    let o = releaseant(&w, &["publish", "--execute", "--max-wait", "0"]);
    let t = text(&o);
    assert_ne!(o.status.code(), Some(0), "{t}");
    assert!(t.contains("max-wait"), "the run says why it stopped: {t}");
    assert_eq!(publishes(&w).len(), 1, "no second upload was tried: {t}");
}

#[test]
fn a_crate_left_out_of_verification_is_recorded_with_its_reason() {
    let w = one();
    let o = releaseant(
        &w,
        &[
            "publish",
            "--no-verify-crate",
            "zze2e-one",
            "--reason",
            "needs CUDA",
        ],
    );
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(
        ledger(&w).contains("verification skipped: needs CUDA"),
        "{}",
        ledger(&w)
    );
}

#[test]
fn retries_run_the_publish_again_and_wait_the_given_pause_between_runs() {
    let w = one();
    fs::write(w.fake.join("fail"), "").unwrap();
    let o = releaseant(
        &w,
        &[
            "publish",
            "--execute",
            "--retries",
            "2",
            "--retry-pause",
            "1",
        ],
    );
    let t = text(&o);
    assert_ne!(o.status.code(), Some(0), "{t}");
    assert_eq!(publishes(&w).len(), 3, "1 run and 2 retries: {t}");
    assert_eq!(
        t.matches("waiting 1 s before the next run").count(),
        2,
        "{t}"
    );
}
