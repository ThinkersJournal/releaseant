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

/// A `cargo` that packages for real, then adds a dependency on `$EXTRA_DEP` to the manifest inside
/// the packaged `$EXTRA_FOR` crate, so the packaged edges differ from the plan's.
const TAMPERING_CARGO_PY: &str = r#"
import glob, io, os, subprocess, sys, tarfile
real = os.environ["REAL_CARGO"]
a = sys.argv[1:]
r = subprocess.run([real] + a)
if a[:1] == ["package"] and r.returncode == 0:
    tdir = a[a.index("--target-dir") + 1]
    for f in glob.glob(os.path.join(tdir, "package", "*.crate")):
        if not os.path.basename(f).startswith(os.environ["EXTRA_FOR"] + "-0"):
            continue
        out = io.BytesIO()
        with tarfile.open(f, "r:gz") as src, tarfile.open(fileobj=out, mode="w:gz") as dst:
            for m in src.getmembers():
                data = src.extractfile(m).read() if m.isfile() else None
                if data is not None and m.name.count("/") == 1 and m.name.endswith("/Cargo.toml"):
                    data += ("\n[dependencies." + os.environ["EXTRA_DEP"] + "]\nversion = \"0.0.1\"\n").encode()
                    m.size = len(data)
                dst.addfile(m, io.BytesIO(data) if data is not None else None)
        open(f, "wb").write(out.getvalue())
sys.exit(r.returncode)
"#;

#[test]
fn a_packaged_manifest_that_differs_from_the_plan_is_named_and_exits_1() {
    let dir = tempfile::tempdir().unwrap();
    let ws = dir.path();
    let pid = std::process::id();
    let name = |s: &str| format!("zzexactdiff-{pid}-{s}");
    let (low, mid, high) = (name("low"), name("mid"), name("high"));
    write(
        &ws.join("Cargo.toml"),
        &format!("[workspace]\nmembers = [\"{low}\", \"{mid}\", \"{high}\"]\nresolver = \"2\"\n"),
    );
    for (n, extra) in [
        (&low, String::new()),
        (&mid, String::new()),
        (
            &high,
            format!("[dependencies]\n{low} = {{ path = \"../{low}\", version = \"0.0.1\" }}\n"),
        ),
    ] {
        write(
            &ws.join(n).join("Cargo.toml"),
            &format!(
                "[package]\nname = \"{n}\"\nversion = \"0.0.1\"\nedition = \"2021\"\ndescription = \"probe\"\nlicense = \"MIT\"\n{extra}"
            ),
        );
        write(&ws.join(n).join("src/lib.rs"), "");
    }
    git(ws, &["init", "-q"]);
    git(ws, &["add", "-A"]);
    git(ws, &["commit", "-qm", "init"]);
    let sha = git(ws, &["rev-parse", "HEAD"]);

    let tools = tempfile::tempdir().unwrap();
    let py = tools.path().join("tamper.py");
    fs::write(&py, TAMPERING_CARGO_PY).unwrap();
    #[cfg(windows)]
    let (shim, body) = (
        tools.path().join("tamper.cmd"),
        format!("@echo off\r\npython \"{}\" %*\r\n", py.display()),
    );
    #[cfg(not(windows))]
    let (shim, body) = (
        tools.path().join("tamper.sh"),
        format!("#!/bin/sh\nexec python3 '{}' \"$@\"\n", py.display()),
    );
    fs::write(&shim, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let plan = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_releaseant"))
            .env("CARGO", &shim)
            .env(
                "REAL_CARGO",
                std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()),
            )
            .env("EXTRA_FOR", &high)
            .env("EXTRA_DEP", &mid)
            .args(["plan", "--exact", "--sha", &sha, "--repo"])
            .arg(ws)
            .args(extra)
            .output()
            .unwrap()
    };
    for extra in [&[][..], &["--check-externals"][..]] {
        let out = plan(extra);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{extra:?}: {err}");
        assert!(
            err.contains(&format!(
                "EDGE DIFFERS: {high}: the plan has [{low}], the packaged manifest has [{low}, {mid}]"
            )),
            "{extra:?}: {err}"
        );
    }
}
