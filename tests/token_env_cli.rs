//! The verification build runs the packaged crates' build scripts: they get no registry token.

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn a_build_script_in_the_verification_build_sees_no_registry_token() {
    let repo = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let r = repo.path();
    std::fs::create_dir_all(r.join("src")).unwrap();
    std::fs::write(
        r.join("Cargo.toml"),
        "[package]\nname = \"zztokenprobe\"\nversion = \"0.0.1\"\nedition = \"2021\"\ndescription = \"probe\"\nlicense = \"MIT\"\n",
    )
    .unwrap();
    std::fs::write(r.join("src/lib.rs"), "").unwrap();
    // The canary is the control: the script does see variables of the run.
    std::fs::write(
        r.join("build.rs"),
        r#"fn main() {
    assert!(std::env::var_os("PROBE_CANARY").is_some(), "canary missing");
    for name in ["CARGO_REGISTRY_TOKEN", "CARGO_REGISTRIES_MINE_TOKEN"] {
        assert!(std::env::var_os(name).is_none(), "{name} is visible");
    }
}
"#,
    )
    .unwrap();
    git(r, &["init", "-q"]);
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "probe"]);
    let sha = git(r, &["rev-parse", "HEAD"]);
    let out = Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .args(["verify", "--sha", &sha, "--repo"])
        .arg(r)
        .env("CARGO_HOME", home.path())
        .env("PROBE_CANARY", "1")
        .env("CARGO_REGISTRY_TOKEN", "dummy-not-a-token")
        .env("CARGO_REGISTRIES_MINE_TOKEN", "dummy-not-a-token")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
}
