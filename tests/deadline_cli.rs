//! A subprocess that never finishes is killed at its deadline, and the run says so.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A program that hangs, after starting a child that holds the same output pipes and hangs too.
fn hanger(dir: &Path) -> PathBuf {
    let src = dir.join("hang.rs");
    std::fs::write(
        &src,
        r#"fn main() {
    if std::env::var_os("HANG_CHILD").is_none() {
        let me = std::env::current_exe().unwrap();
        let _ = std::process::Command::new(me).env("HANG_CHILD", "1").spawn();
    }
    std::thread::sleep(std::time::Duration::from_secs(40));
}
"#,
    )
    .unwrap();
    let exe = dir.join(format!("hang{}", std::env::consts::EXE_SUFFIX));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let built = Command::new(rustc)
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(built.success());
    exe
}

/// A throwaway git repository holding one tiny crate: the test must not depend on the tree it runs in
/// (a mutation run copies the source tree without `.git`).
fn fixture_repo(dir: &Path) -> (PathBuf, String) {
    let repo = dir.join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"zz-deadline-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(repo.join("src/lib.rs"), "").unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fixture"]);
    let sha = git(&["rev-parse", "HEAD"]).trim().to_owned();
    assert_eq!(sha.len(), 40, "not a SHA: {sha:?}");
    (repo, sha)
}

fn plan(cargo: &Path, limit: &str) -> (Option<i32>, String, Duration) {
    let tmp = tempfile::tempdir().unwrap();
    let (repo, sha) = fixture_repo(tmp.path());
    let started = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .args(["plan", "--repo"])
        .arg(&repo)
        .args(["--sha", &sha])
        .env("CARGO", cargo)
        .env("RELEASEANT_CARGO_TIMEOUT_SECS", limit)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        started.elapsed(),
    )
}

#[test]
fn a_hanging_cargo_is_killed_at_the_deadline() {
    let tmp = tempfile::tempdir().unwrap();
    let (code, err, took) = plan(&hanger(tmp.path()), "2");
    assert!(took < Duration::from_secs(25), "took {took:?}: {err}");
    assert_ne!(code, Some(0), "{err}");
    assert!(err.contains("did not finish within 2s"), "{err}");
    assert!(err.contains("RELEASEANT_CARGO_TIMEOUT_SECS"), "{err}");
}

#[test]
fn a_limit_that_is_not_a_positive_number_is_refused() {
    for bad in ["0", "ten"] {
        let (code, err, _) = plan(Path::new("cargo"), bad);
        assert_ne!(code, Some(0), "{bad}: {err}");
        assert!(
            err.contains("RELEASEANT_CARGO_TIMEOUT_SECS"),
            "{bad}: {err}"
        );
    }
}
