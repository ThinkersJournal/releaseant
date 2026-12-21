//! `$RELEASEANT_INDEX_URL`: a loopback value is used and announced, so a dry run asked to look the
//! crate up at a closed local port cannot have reached the public index.

use std::fs;
use std::net::TcpListener;
use std::process::Command;

fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn a_loopback_index_override_is_used_and_announced() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "t"]);
    git(&repo, &["config", "user.email", "t@example.invalid"]);
    fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"zzidx-one\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\n",
    )
    .unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let home = tempfile::tempdir().unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .env("RELEASEANT_INDEX_URL", format!("http://127.0.0.1:{port}"))
        .env("CARGO_HOME", home.path())
        .env_remove("CARGO_REGISTRY_TOKEN")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
        .args(["publish", "--repo"])
        .arg(&repo)
        .args(["--sha", &sha])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    let out = String::from_utf8_lossy(&o.stdout);
    let note = format!("note: crates index lookups go to http://127.0.0.1:{port}");
    assert!(err.contains(&note), "stderr: {err}\nstdout: {out}");
    assert!(
        format!("{out}{err}").contains("registry lookup failed"),
        "the lookup at the closed port failed, so the public index was not asked: {out}{err}"
    );
    assert_ne!(o.status.code(), Some(0), "{out}{err}");
}
