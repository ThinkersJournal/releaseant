//! A fake `cargo` and a loopback sparse index, for whole-release tests without the network.

use std::fs;
use std::path::Path;

/// A stand-in for `cargo` that does everything for real except `publish`: that logs its arguments
/// in `$FAKE_DIR/calls.txt`, then (unless `$FAKE_DIR/fail` exists) packages the crate with the real
/// cargo (`$REAL_CARGO`), records the package's SHA-256 in `$FAKE_DIR/<crate>.ck` for [`IndexStub`]
/// and prints the line cargo prints on success. A `fail` file makes it print an error and exit 101; a `rate-limit-once` file makes the next publish
/// print crates.io's 429 (retry after six seconds) and is removed by it.
pub const FAKE_CARGO_PY: &str = r#"
import hashlib, os, subprocess, sys, time
real = os.environ["REAL_CARGO"]
d = os.environ["FAKE_DIR"]
a = sys.argv[1:]
if a[:1] == ["publish"]:
    open(os.path.join(d, "calls.txt"), "a").write(" ".join(a) + "\n")
    if os.path.exists(os.path.join(d, "rate-limit-once")):
        os.remove(os.path.join(d, "rate-limit-once"))
        when = time.strftime("%a, %d %b %Y %H:%M:%S", time.gmtime(time.time() + 6))
        print("error: failed to publish to registry at https://crates.io")
        print("")
        print("Caused by:")
        print("  the remote server responded with an error (status 429 Too Many Requests): You have published too many new crates. Please try again after " + when + " GMT and see https://crates.io/docs/rate-limits for more details.")
        sys.exit(101)
    if os.path.exists(os.path.join(d, "fail")):
        print("error: the fake cargo was told to fail")
        sys.exit(101)
    spec = a[a.index("-p") + 1]
    tdir = a[a.index("--target-dir") + 1]
    r = subprocess.run([real, "package", "-p", spec, "--target-dir", tdir, "--no-verify", "--allow-dirty"],
                       capture_output=True, text=True)
    if r.returncode != 0:
        sys.stderr.write(r.stdout + r.stderr)
        sys.exit(r.returncode)
    name, ver = spec.split("@")
    crate = os.path.join(tdir, "package", name + "-" + ver + ".crate")
    ck = hashlib.sha256(open(crate, "rb").read()).hexdigest()
    open(os.path.join(d, name + ".ck"), "w").write(ck)
    print("    Published " + name + " v" + ver + " at registry `crates-io`")
    sys.exit(0)
sys.exit(subprocess.run([real] + a).returncode)
"#;

/// Write the fake cargo into `dir` and return the program to put in `$CARGO`.
pub fn fake_cargo(dir: &Path) -> std::path::PathBuf {
    let py = dir.join("fake_cargo.py");
    fs::write(&py, FAKE_CARGO_PY).unwrap();
    #[cfg(windows)]
    let (path, body) = (
        dir.join("fake-cargo.cmd"),
        format!("@echo off\r\npython \"{}\" %*\r\n", py.display()),
    );
    #[cfg(not(windows))]
    let (path, body) = (
        dir.join("fake-cargo.sh"),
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

/// A loopback sparse index: a crate is listed once `$FAKE_DIR/<crate>.ck` exists (written by the
/// fake cargo's `publish`), with that checksum; any other path answers 404.
pub fn index_stub(dir: &Path) -> String {
    use std::io::{Read, Write};
    let dir = dir.to_path_buf();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path = req
                .lines()
                .next()
                .and_then(|l| l.split(' ').nth(1))
                .unwrap_or("/")
                .trim_start_matches('/')
                .to_owned();
            let name = path.rsplit('/').next().unwrap_or("").to_owned();
            let body = fs::read_to_string(dir.join(format!("{name}.ck"))).ok().map(|ck| {
                format!(
                    "{{\"name\":\"{name}\",\"vers\":\"0.1.0\",\"cksum\":\"{}\",\"yanked\":false}}\n",
                    ck.trim()
                )
            });
            let _ = match body {
                Some(b) => write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}",
                    b.len()
                ),
                None => write!(
                    s,
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
            };
        }
    });
    format!("http://127.0.0.1:{port}")
}
