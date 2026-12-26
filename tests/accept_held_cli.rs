//! README: "`--accept-held` does not exist." The real binary refuses the flag as unknown, with
//! status 2, before it looks at anything else; the control is the same command without the flag,
//! which is not refused for an unknown argument.

use std::process::{Command, Output};

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn run(extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_releaseant"))
        .args(["publish", "--sha", SHA])
        .args(extra)
        .env_remove("CARGO_REGISTRY_TOKEN")
        .output()
        .unwrap()
}

#[test]
fn accept_held_is_not_a_flag_and_the_refusal_says_so_with_status_2() {
    let out = run(&["--accept-held"]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.contains("--accept-held"), "{err}");
    assert!(err.contains("unexpected argument"), "{err}");
}

#[test]
fn the_same_command_without_the_flag_is_not_refused_as_an_unknown_argument() {
    let out = run(&[]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("unexpected argument"), "{err}");
}
