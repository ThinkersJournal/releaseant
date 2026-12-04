//! One writer per ledger: while a command holds a ledger's lock, another `publish` or `yank` on the same
//! ledger is refused before it reads or writes it. No network and no credentials: every command here is
//! a dry run that stops before it would need either.

use std::fs::{self, File, OpenOptions};
use std::path::Path;
use std::process::{Command, Output};

const TORN: &str = "{\"ts\":\"x\",\"run\":\"other";

fn releaseant(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .env("CARGO_HOME", dir.join("empty-cargo-home"))
        .env_remove("CARGO_REGISTRY_TOKEN")
        .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

/// Hold the lock the way another run would.
fn hold(ledger: &Path) -> File {
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(ledger.with_extension("jsonl.lock"))
        .unwrap();
    f.try_lock().unwrap();
    f
}

fn commands() -> [Vec<&'static str>; 2] {
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
    [
        vec![
            "publish",
            "--repo",
            "no-such-repo",
            // Without it the commit is read for declared artifacts first, which needs no ledger.
            "--crates-only",
            "--sha",
            SHA,
            "--ledger",
            "ledger.jsonl",
        ],
        vec![
            "yank",
            "zz-lock-fixture",
            "0.1.0",
            "--reason",
            "other:test",
            "--ledger",
            "ledger.jsonl",
        ],
    ]
}

#[test]
fn a_held_ledger_refuses_publish_and_yank_and_leaves_it_untouched() {
    for args in commands() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = dir.path().join("ledger.jsonl");
        // What another run's write looks like while it is still in progress: no newline yet.
        fs::write(&ledger, TORN).unwrap();
        let held = hold(&ledger);

        let out = releaseant(dir.path(), &args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert!(
            err.contains("another releaseant run is using"),
            "{args:?}: {err}"
        );
        assert_eq!(fs::read_to_string(&ledger).unwrap(), TORN, "{args:?}");

        // Positive control: once released, the same command gets past the lock (and fails later,
        // for its own reason).
        drop(held);
        let out = releaseant(dir.path(), &args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !err.contains("another releaseant run is using"),
            "{args:?}: {err}"
        );
    }
}
