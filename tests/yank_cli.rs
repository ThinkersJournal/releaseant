//! `releaseant yank` through the real binary: the dry run, every refusal, and `--execute` with its
//! exit statuses. Nothing here can yank a real crate: `$CARGO` names a fake that only records its
//! arguments, `CARGO_HOME` is empty and no token variable is set (policy: the tool never yanks
//! without the PM's word, so no test may reach `cargo yank` for real).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";
const LONG_OTHER: &str = "other:this explanation is comfortably longer than forty characters";

fn line(sha: &str, name: &str, version: &str, event: &str, detail: &str) -> String {
    format!(
        "{{\"ts\":\"2026-12-19T00:00:00Z\",\"run\":\"r\",\"sha\":\"{sha}\",\"crate\":\"{name}\",\"version\":\"{version}\",\"event\":\"{event}\",\"detail\":\"{detail}\"}}\n"
    )
}

/// A fake `cargo`: appends its arguments to `calls.txt` and exits with `status`.
fn fake_cargo(dir: &Path, status: i32) -> PathBuf {
    let calls = dir.join("calls.txt");
    #[cfg(windows)]
    let (path, body) = (
        dir.join("fake-cargo.cmd"),
        format!(
            "@echo off\r\necho %* >> \"{}\"\r\nexit /b {status}\r\n",
            calls.display()
        ),
    );
    #[cfg(not(windows))]
    let (path, body) = (
        dir.join("fake-cargo.sh"),
        format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\necho 'fake cargo says no' >&2\nexit {status}\n",
            calls.display()
        ),
    );
    fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

fn run(dir: &Path, cargo: &Path, args: &[&str]) -> Output {
    // A freshly written script can be "text file busy" while a sibling test forks; try again.
    for _ in 0..5 {
        let out = Command::new(env!("CARGO_BIN_EXE_releaseant"))
            .env("CARGO", cargo)
            .env("CARGO_HOME", dir.join("empty-cargo-home"))
            .env_remove("CARGO_REGISTRY_TOKEN")
            .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
            .current_dir(dir)
            .arg("yank")
            .args(args)
            .output()
            .unwrap();
        if !String::from_utf8_lossy(&out.stderr).contains("Text file busy") {
            return out;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!("the fake cargo stayed busy");
}

fn out_text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n")
}

fn err_text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n")
}

/// A directory holding a ledger that says `zz-fixture@0.1.0` was published and read back, plus a
/// fake cargo that exits with `status`.
fn setup(status: i32) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("ledger.jsonl"),
        line(SHA, "zz-fixture", "0.1.0", "visible", "read back"),
    )
    .unwrap();
    let cargo = fake_cargo(dir.path(), status);
    (dir, cargo)
}

fn calls(dir: &Path) -> String {
    fs::read_to_string(dir.join("calls.txt")).unwrap_or_default()
}

#[test]
fn a_dry_run_says_what_it_would_do_and_changes_nothing() {
    let (dir, cargo) = setup(0);
    let before = fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap();
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "0.1.0",
            "--reason",
            LONG_OTHER,
            "--ledger",
            "ledger.jsonl",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_text(&o));
    assert_eq!(
        out_text(&o),
        "dry run: would yank zz-fixture@0.1.0 (use --execute)\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap(),
        before
    );
    assert_eq!(calls(dir.path()), "", "a dry run must not call cargo");
}

#[test]
fn execute_writes_the_event_then_runs_cargo_yank() {
    let (dir, cargo) = setup(0);
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "0.1.0",
            "--reason",
            "security: RUSTSEC-0000-0000 in a dependency",
            "--ledger",
            "ledger.jsonl",
            "--execute",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_text(&o));
    assert_eq!(out_text(&o), "yanked zz-fixture@0.1.0\n");
    let c = calls(dir.path());
    assert!(
        c.contains("yank --version 0.1.0 zz-fixture"),
        "cargo was called with: {c:?}"
    );
    let ledger = fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap();
    let last = ledger.lines().last().unwrap();
    assert!(
        last.contains("\"event\":\"yanked\"") && last.contains("RUSTSEC-0000-0000"),
        "{last}"
    );
    assert!(
        last.contains(SHA),
        "the event names the published commit: {last}"
    );
}

#[test]
fn a_failed_cargo_yank_exits_2_and_leaves_both_records() {
    let (dir, cargo) = setup(101);
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "0.1.0",
            "--reason",
            LONG_OTHER,
            "--ledger",
            "ledger.jsonl",
            "--execute",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", out_text(&o));
    assert!(
        err_text(&o).starts_with("error: cargo yank failed: "),
        "{}",
        err_text(&o)
    );
    assert_eq!(out_text(&o), "");
    let ledger = fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap();
    assert!(
        ledger.contains("\"event\":\"yanked\""),
        "the attempt is recorded first"
    );
    assert!(
        ledger.contains("yank failed:"),
        "the failure is recorded: {ledger}"
    );
}

/// Each refusal: the arguments, the exact stderr line, exit status 2, no cargo call, ledger untouched.
#[test]
fn every_refusal_exits_2_before_cargo_and_leaves_the_ledger_alone() {
    let cases: [(&[&str], &str); 5] = [
        (
            &["zz-fixture", "0.1.0", "--reason", "no colon here"],
            "error: reason must be `kind:text` with kind one of security, broken-build, wrong-contents, licence, other: \"no colon here\"",
        ),
        (
            &["zz-fixture", "0.1.0", "--reason", "mystery:why"],
            "error: reason must be `kind:text` with kind one of security, broken-build, wrong-contents, licence, other: \"mystery:why\"",
        ),
        (
            &["zz-fixture", "0.1.0", "--reason", "licence:   "],
            "error: reason must be `kind:text` with kind one of security, broken-build, wrong-contents, licence, other: \"licence:   \"",
        ),
        (
            &["zz-fixture", "0.1.0", "--reason", "other:too short"],
            "error: an `other` reason needs at least 40 characters of explanation",
        ),
        (
            &[
                "zz-fixture",
                "0.2.0",
                "--reason",
                "broken-build: does not compile",
            ],
            "error: zz-fixture@0.2.0 is not recorded as published by this tool",
        ),
    ];
    for (args, want) in cases {
        for execute in [false, true] {
            let (dir, cargo) = setup(0);
            let before = fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap();
            let mut a: Vec<&str> = args.to_vec();
            a.extend(["--ledger", "ledger.jsonl"]);
            if execute {
                a.push("--execute");
            }
            let o = run(dir.path(), &cargo, &a);
            assert_eq!(o.status.code(), Some(2), "{a:?}: {}", out_text(&o));
            assert_eq!(err_text(&o).trim_end(), want, "{a:?}");
            assert_eq!(out_text(&o), "", "{a:?}");
            assert_eq!(calls(dir.path()), "", "{a:?}: cargo must not run");
            assert_eq!(
                fs::read_to_string(dir.path().join("ledger.jsonl")).unwrap(),
                before,
                "{a:?}"
            );
        }
    }
}

/// A version the ledger holds for another crate, or only as an upload that was never read back,
/// is not "published by this tool".
#[test]
fn an_unfinished_or_foreign_entry_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let cargo = fake_cargo(dir.path(), 0);
    let ledger = [
        line(OTHER_SHA, "zz-fixture", "0.1.0", "upload_started", ""),
        line(SHA, "zz-other", "0.1.0", "visible", "read back"),
    ]
    .concat();
    fs::write(dir.path().join("ledger.jsonl"), ledger).unwrap();
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "0.1.0",
            "--reason",
            "broken-build: x",
            "--ledger",
            "ledger.jsonl",
            "--execute",
        ],
    );
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        err_text(&o).trim_end(),
        "error: zz-fixture@0.1.0 is not recorded as published by this tool"
    );
    assert_eq!(calls(dir.path()), "");
}

/// A resumed run that found the version on the registry after an upload from the same commit counts.
#[test]
fn a_resumed_upload_counts_as_published() {
    let dir = tempfile::tempdir().unwrap();
    let cargo = fake_cargo(dir.path(), 0);
    let ledger = [
        line(SHA, "zz-fixture", "0.1.0", "upload_started", ""),
        line(
            SHA,
            "zz-fixture",
            "0.1.0",
            "classified",
            "already-published",
        ),
    ]
    .concat();
    fs::write(dir.path().join("ledger.jsonl"), ledger).unwrap();
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "0.1.0",
            "--reason",
            "broken-build: x",
            "--ledger",
            "ledger.jsonl",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_text(&o));
    assert_eq!(
        out_text(&o),
        "dry run: would yank zz-fixture@0.1.0 (use --execute)\n"
    );
}

#[test]
fn a_bad_version_or_missing_reason_is_a_usage_error() {
    let (dir, cargo) = setup(0);
    let o = run(
        dir.path(),
        &cargo,
        &["zz-fixture", "0.1.0", "--ledger", "ledger.jsonl"],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(err_text(&o).contains("--reason"), "{}", err_text(&o));
    let o = run(
        dir.path(),
        &cargo,
        &[
            "zz-fixture",
            "not-a-version",
            "--reason",
            "licence: x",
            "--ledger",
            "ledger.jsonl",
        ],
    );
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(calls(dir.path()), "");
}
