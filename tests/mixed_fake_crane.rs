//! `Mixed::after_crates` promotes the declared images after the crates: with a fake `crane` (`$CRANE`)
//! that says the declared digest is not in the repository, promotion must fail, and a declared image
//! must have made `Mixed` exist at all. One test, because it sets environment variables for the process.

use std::fs;
use std::path::Path;
use std::process::Command;

use releaseant::artifacts_cmd::{Mixed, Request};
use releaseant::cargo::Cargo;
use releaseant::pipeline::CrateStepHooks;
use releaseant::run::RunContext;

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

const FAKE_CRANE_PY: &str = r#"import sys
if sys.argv[1] == "digest":
    sys.stderr.write("Error: GET https://x/v2/o/app/manifests/sha256: MANIFEST_UNKNOWN: manifest unknown\n")
    sys.exit(1)
sys.stderr.write("unexpected crane call: %s\n" % sys.argv[1:])
sys.exit(2)
"#;

fn fake_crane(dir: &Path) -> std::path::PathBuf {
    let py = dir.join("fake_crane.py");
    fs::write(&py, FAKE_CRANE_PY).unwrap();
    #[cfg(windows)]
    let (path, body) = (
        dir.join("fake-crane.cmd"),
        format!("@echo off\r\npython \"{}\" %*\r\n", py.display()),
    );
    #[cfg(not(windows))]
    let (path, body) = (
        dir.join("fake-crane.sh"),
        format!("#!/bin/sh\nexec python3 '{}' \"$@\"\n", py.display()),
    );
    fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

#[test]
fn promoting_an_image_that_is_not_in_the_repository_fails_the_after_crates_step() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "t"]);
    git(&repo, &["config", "user.email", "t@example.invalid"]);
    fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"zzmixed-img\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\nrepository = \"https://github.com/o/n\"\n",
    )
    .unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    fs::write(
        repo.join("releaseant.toml"),
        format!(
            "[[artifact]]\nname = \"img\"\nkind = \"image\"\nsource = \"dir:img\"\ndigest = \"sha256:{}\"\ntarget = \"docker.io/o/app\"\ntags = [\"0.1.0\"]\nplatforms = [\"linux/amd64\"]\n",
            "a".repeat(64)
        ),
    )
    .unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    let art = dir.path().join("artifacts");
    fs::create_dir_all(art.join("img")).unwrap();
    let fake = dir.path().join("fakes");
    fs::create_dir_all(&fake).unwrap();
    let gh = fake_gh_support::fake_gh(&fake);
    let crane = fake_crane(&fake);
    // SAFETY: this binary has this one test, so no other thread reads the environment meanwhile.
    unsafe {
        std::env::set_var("GH", &gh);
        std::env::set_var("FAKE_GH_DIR", &fake);
        std::env::set_var("CRANE", &crane);
    }
    let ledger = dir.path().join("ledger.jsonl");
    let req = Request {
        repo: &repo,
        sha: &sha,
        ledger: &ledger,
        artifacts_dir: Some(&art),
        repo_override: None,
        tag_version: None,
        execute: true,
        max_wait: None,
    };
    let mixed = Mixed::prepare(&Cargo::from_env(), &req)
        .unwrap()
        .expect("the commit declares an image");
    let ctx = RunContext {
        run_id: "r-img".into(),
        sha: sha.clone(),
    };
    let err = mixed
        .after_crates(&ctx)
        .expect_err("an image that was never staged cannot be promoted");
    assert!(err.contains("an image could not be tagged"), "{err:?}");
    let ledger_text = fs::read_to_string(&ledger).unwrap();
    assert!(ledger_text.contains("\"img\""), "{ledger_text}");
}
