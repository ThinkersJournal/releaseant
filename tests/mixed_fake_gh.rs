//! `Mixed`, the artifact steps of a mixed release, driven as the library calls them around the crate
//! step, against a fake `gh` (`$GH`, see `tests/support`): no network, no crate upload, no real forge.
//! One test, because it sets environment variables for the process.

use std::fs;
use std::path::Path;
use std::process::Command;

use releaseant::artifacts_cmd::{Mixed, Request};
use releaseant::cargo::Cargo;
use releaseant::pipeline::CrateStepHooks;
use releaseant::run::RunContext;
use sha2::{Digest, Sha256};

#[path = "support/fake_gh.rs"]
mod fake_gh_support;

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

#[test]
fn mixed_stages_before_the_crates_and_publishes_the_draft_last_through_a_fake_forge() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "t"]);
    git(&repo, &["config", "user.email", "t@example.invalid"]);
    let body = b"fixture installer bytes";
    let mut hex = String::new();
    for b in Sha256::digest(body) {
        use std::fmt::Write as _;
        write!(hex, "{b:02x}").unwrap();
    }
    fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"zzmixed-one\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\nrepository = \"https://github.com/o/n\"\n",
    )
    .unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    fs::write(
        repo.join("releaseant.toml"),
        format!(
            "[[artifact]]\nname = \"x.msi\"\nkind = \"file\"\npath = \"x.msi\"\nsha256 = \"{hex}\"\ntarget = \"github-release\"\n"
        ),
    )
    .unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    let art = dir.path().join("artifacts");
    fs::create_dir_all(&art).unwrap();
    fs::write(art.join("x.msi"), body).unwrap();
    let fake = dir.path().join("fakegh");
    fs::create_dir_all(&fake).unwrap();
    let gh = fake_gh_support::fake_gh(&fake);
    // SAFETY: this binary has this one test, so no other thread reads the environment meanwhile.
    unsafe {
        std::env::set_var("GH", &gh);
        std::env::set_var("FAKE_GH_DIR", &fake);
    }
    let ledger = dir.path().join("ledger.jsonl");
    let state = || fs::read_to_string(fake.join("state.json")).unwrap_or_default();

    // A dry run needs no directory: the guard is for `--execute` only.
    let dry = Request {
        repo: &repo,
        sha: &sha,
        ledger: &ledger,
        artifacts_dir: None,
        repo_override: None,
        tag_version: None,
        execute: false,
        max_wait: None,
    };
    assert!(
        Mixed::prepare(&Cargo::from_env(), &dry).unwrap().is_some(),
        "a dry run without --artifacts-dir prepares"
    );
    let exec_no_dir = Request {
        execute: true,
        ..dry
    };
    let e = Mixed::prepare(&Cargo::from_env(), &exec_no_dir)
        .err()
        .expect("an executed release without --artifacts-dir refuses");
    assert!(e.to_string().contains("--artifacts-dir"), "{e}");

    let req = Request {
        artifacts_dir: Some(&art),
        ..exec_no_dir
    };
    let mixed = Mixed::prepare(&Cargo::from_env(), &req)
        .unwrap()
        .expect("the commit declares an artifact");
    assert_eq!(mixed.tag(), "v0.1.0");

    let ctx = RunContext {
        run_id: "r-mixed".into(),
        sha: sha.clone(),
    };
    assert!(state().is_empty(), "nothing before the hook runs");
    mixed.before_crates(&ctx).unwrap();
    let staged = state();
    assert!(staged.contains("x.msi"), "the asset was staged: {staged}");
    assert!(
        staged.contains("\"draft\": true"),
        "still a draft before the crates: {staged}"
    );
    let ledger_text = fs::read_to_string(&ledger).unwrap();
    assert!(ledger_text.contains("x.msi"), "{ledger_text}");

    mixed.after_crates(&ctx).unwrap();
    assert!(
        state().contains("\"draft\": true"),
        "promotion alone does not publish the release"
    );
    mixed.finish().unwrap();
    assert!(
        state().contains("\"draft\": false"),
        "the draft is published last: {}",
        state()
    );
}
