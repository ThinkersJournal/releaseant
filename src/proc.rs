//! Every `git`, `gh`, `crane` and `cargo` subprocess runs through here: no stdin, no interactive
//! prompt, and a deadline after which the process and its descendants are killed.

use std::io::{self, BufRead, BufReader, Read};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

/// How long the pipes may stay open after the process itself has exited (a daemon it left behind,
/// such as a credential cache or a compiler cache, holds them).
const LINGER: Duration = Duration::from_secs(5);

const TICK: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, Copy)]
pub(crate) enum Tool {
    Git,
    Gh,
    Crane,
    Cargo,
}

impl Tool {
    fn name(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Gh => "gh",
            Self::Crane => "crane",
            Self::Cargo => "cargo",
        }
    }

    fn variable(self) -> &'static str {
        match self {
            Self::Git => "RELEASEANT_GIT_TIMEOUT_SECS",
            Self::Gh => "RELEASEANT_GH_TIMEOUT_SECS",
            Self::Crane => "RELEASEANT_CRANE_TIMEOUT_SECS",
            Self::Cargo => "RELEASEANT_CARGO_TIMEOUT_SECS",
        }
    }

    /// Generous: a limit is there to end a hang, not to hurry a large upload or build.
    fn default_secs(self) -> u64 {
        match self {
            Self::Git => 600,
            Self::Gh => 1800,
            Self::Crane => 3600,
            Self::Cargo => 7200,
        }
    }

    fn limit(self) -> io::Result<Duration> {
        let Some(text) = std::env::var_os(self.variable()) else {
            return Ok(Duration::from_secs(self.default_secs()));
        };
        match text.to_str().and_then(|t| t.parse::<u64>().ok()) {
            Some(n) if n > 0 => Ok(Duration::from_secs(n)),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{} must be a whole number of seconds above 0, not {text:?}",
                    self.variable()
                ),
            )),
        }
    }
}

enum Piece {
    Out(Vec<u8>),
    Err(Vec<u8>),
}

/// [`Command::output`] with the deadline for `tool`.
pub(crate) fn output(cmd: &mut Command, tool: Tool) -> io::Result<Output> {
    lines(cmd, tool, &mut |_| {})
}

/// [`output`], also handing each stderr line to `on_err_line` as it arrives.
///
/// An [`io::ErrorKind::TimedOut`] error means the process was started and killed: whatever it was
/// doing may or may not have happened.
pub(crate) fn lines(
    cmd: &mut Command,
    tool: Tool,
    on_err_line: &mut dyn FnMut(&[u8]),
) -> io::Result<Output> {
    let limit = tool.limit()?;
    // git, cargo's git and gh would otherwise wait for a person to type a password.
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut deadline = Instant::now().checked_add(limit);
    let mut child = cmd.spawn()?;
    let (tx, rx) = mpsc::channel();
    let mut stdout = child.stdout.take().expect("stdout is piped");
    let tx_out = tx.clone();
    // The readers are never joined: a descendant that survives the kill may hold a pipe open.
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n @ 1..) = stdout.read(&mut buf) {
            if tx_out.send(Piece::Out(buf[..n].to_vec())).is_err() {
                break;
            }
        }
    });
    let mut stderr = BufReader::new(child.stderr.take().expect("stderr is piped"));
    std::thread::spawn(move || {
        loop {
            let mut line = Vec::new();
            match stderr.read_until(b'\n', &mut line) {
                Ok(1..) if tx.send(Piece::Err(line)).is_ok() => {}
                _ => break,
            }
        }
    });
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut status = None;
    let mut open = true;
    loop {
        if status.is_none() {
            status = child.try_wait()?;
            if status.is_some() {
                deadline = Instant::now().checked_add(LINGER);
            }
        }
        if let (Some(status), false) = (status, open) {
            return Ok(Output {
                status,
                stdout: out,
                stderr: err,
            });
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            if let Some(status) = status {
                return Ok(Output {
                    status,
                    stdout: out,
                    stderr: err,
                });
            }
            kill_tree(&mut child);
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "{} did not finish within {}s and was killed ({} raises the limit)",
                    tool.name(),
                    limit.as_secs(),
                    tool.variable()
                ),
            ));
        }
        if open {
            match rx.recv_timeout(TICK) {
                Ok(Piece::Out(bytes)) => out.extend(bytes),
                Ok(Piece::Err(line)) => {
                    on_err_line(&line);
                    err.extend(line);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => open = false,
            }
        } else {
            std::thread::sleep(TICK);
        }
    }
}

/// Kill the process and what it started (`git` starts `ssh`, `cargo` starts `rustc`). Best effort.
fn kill_tree(child: &mut Child) {
    let quiet = |program: &str, args: &[&str]| {
        let _ = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    };
    if cfg!(windows) {
        quiet("taskkill", &["/T", "/F", "/PID", &child.id().to_string()]);
    } else if let Ok(table) = Command::new("ps")
        .args(["-A", "-o", "pid=", "-o", "ppid="])
        .stdin(Stdio::null())
        .output()
    {
        for pid in descendants(&String::from_utf8_lossy(&table.stdout), child.id()) {
            quiet("kill", &["-KILL", &pid.to_string()]);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The processes below `root` in a `pid ppid` table.
fn descendants(table: &str, root: u32) -> Vec<u32> {
    let pairs: Vec<(u32, u32)> = table
        .lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace().map(str::parse);
            Some((f.next()?.ok()?, f.next()?.ok()?))
        })
        .collect();
    let mut found = vec![root];
    let mut next = 0;
    while next < found.len() {
        for &(pid, parent) in &pairs {
            if parent == found[next] && !found.contains(&pid) {
                found.push(pid);
            }
        }
        next += 1;
    }
    found.split_off(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descendants_are_all_levels_below_the_root_and_nothing_else() {
        let table = "  1 0\n 10 1\n 11 10\n 12 11\n 20 1\njunk\n";
        assert_eq!(descendants(table, 10), [11, 12]);
        assert!(descendants(table, 12).is_empty());
    }

    #[test]
    fn the_child_is_told_never_to_prompt() {
        let mut c = Command::new("git");
        c.args([
            "-c",
            "alias.p=!echo $GIT_TERMINAL_PROMPT $GCM_INTERACTIVE $GH_PROMPT_DISABLED",
            "p",
        ]);
        let out = output(&mut c, Tool::Git).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "0 never 1");
    }

    // The grandchild's pid comes back through a file; `ps` then says whether it still runs.
    #[cfg(unix)]
    #[test]
    fn killing_the_tree_ends_a_grandchild_too() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("pid");
        let mut child = Command::new("sh")
            .args(["-c", "sleep 40 & echo $! > \"$0\"; wait"])
            .arg(&file)
            .spawn()
            .unwrap();
        let started = Instant::now();
        let pid = loop {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            if text.ends_with('\n') {
                break text.trim().to_owned();
            }
            assert!(started.elapsed() < Duration::from_secs(10), "no pid");
            std::thread::sleep(TICK);
        };
        let alive = || {
            let out = Command::new("ps")
                .args(["-o", "stat=", "-p", &pid])
                .output()
                .unwrap();
            let state = String::from_utf8_lossy(&out.stdout);
            // A zombie has ended; it only waits to be reaped.
            !state.trim().is_empty() && !state.trim().starts_with('Z')
        };
        assert!(alive(), "the grandchild never ran");
        kill_tree(&mut child);
        let killed = Instant::now();
        while alive() {
            assert!(killed.elapsed() < Duration::from_secs(10), "{pid} survived");
            std::thread::sleep(TICK);
        }
    }

    // The control for the deadline: a run within it returns both streams and the status.
    #[test]
    fn a_finished_process_returns_what_command_output_returns() {
        let run = |sub: &str| {
            let mut c = Command::new("git");
            c.arg(sub);
            output(&mut c, Tool::Git).unwrap()
        };
        let good = run("--version");
        assert!(good.status.success() && good.stdout.starts_with(b"git version "));
        let bad = run("no-such-subcommand-zz");
        assert!(!bad.status.success() && !bad.stderr.is_empty());
    }

    // The README's table of time limits is the defaults: a changed number must fail here, and so
    // must a tool whose variable is not the one the README names.
    #[test]
    fn the_documented_time_limits_and_their_variables_are_the_defaults() {
        let rows = [
            (Tool::Git, 600, "RELEASEANT_GIT_TIMEOUT_SECS"),
            (Tool::Gh, 1800, "RELEASEANT_GH_TIMEOUT_SECS"),
            (Tool::Crane, 3600, "RELEASEANT_CRANE_TIMEOUT_SECS"),
            (Tool::Cargo, 7200, "RELEASEANT_CARGO_TIMEOUT_SECS"),
        ];
        for (tool, secs, variable) in rows {
            assert_eq!(tool.default_secs(), secs, "{}", tool.name());
            assert_eq!(tool.variable(), variable, "{}", tool.name());
        }
    }
}
