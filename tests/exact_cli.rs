//! `plan --exact` over real `cargo package`: a versioned dependency is an edge, a path-only
//! dev-dependency is stripped, and both rules agree (DESIGN section 2).

use std::fs;
use std::path::Path;
use std::process::Command;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn the_packaged_manifests_agree_with_the_usual_rule() {
    let dir = tempfile::tempdir().unwrap();
    let ws = dir.path();
    let pid = std::process::id();
    let (low, high) = (format!("zzexact-{pid}-low"), format!("zzexact-{pid}-high"));
    write(
        &ws.join("Cargo.toml"),
        &format!("[workspace]\nmembers = [\"{low}\", \"{high}\"]\nresolver = \"2\"\n"),
    );
    for (name, extra) in [
        (
            &low,
            format!("[dev-dependencies]\n{high} = {{ path = \"../{high}\" }}\n"),
        ),
        (
            &high,
            format!("[dependencies]\n{low} = {{ path = \"../{low}\", version = \"0.0.1\" }}\n"),
        ),
    ] {
        write(
            &ws.join(name).join("Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"0.0.1\"\nedition = \"2021\"\ndescription = \"probe\"\nlicense = \"MIT\"\n{extra}"
            ),
        );
        write(&ws.join(name).join("src/lib.rs"), "");
    }
    git(ws, &["init", "-q"]);
    git(ws, &["add", "-A"]);
    git(ws, &["commit", "-qm", "init"]);
    let sha = git(ws, &["rev-parse", "HEAD"]);

    let out = Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .args(["plan", "--exact", "--sha", &sha, "--repo"])
        .arg(ws)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace('\r', ""),
        format!("{low} 0.0.1\n{high} 0.0.1\n")
    );
    assert!(
        err.contains("exact: the packaged manifests give the same edges"),
        "{err}"
    );

    // `verify --only` builds the named crate alone; the crate it depends on is still patched in.
    let verify = |only: &str| {
        Command::new(env!("CARGO_BIN_EXE_releaseant"))
            .args(["verify", "--only", only, "--sha", &sha, "--repo"])
            .arg(ws)
            .output()
            .unwrap()
    };
    let out = verify(&high);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace('\r', ""),
        format!("{high}: verified\n")
    );
    let out = verify("zzexact-no-such-crate");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(0));
    assert!(err.contains("zzexact-no-such-crate"), "{err}");
}
