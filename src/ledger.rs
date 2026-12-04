//! The append-only JSON Lines ledger (DESIGN section 5).
//!
//! The ledger is a record, not the source of truth: whether a crate is published is the registry's
//! answer. Each event is written and synced **before** the action it announces.

use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::{Deserialize, Serialize};

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// A crate is in the plan of this run.
    Planned,
    /// The package was extracted and built.
    Verified,
    /// A recorded exception to a rule (for example skipped verification), with its reason.
    Exception,
    /// An upload is about to start.
    UploadStarted,
    /// An upload returned.
    UploadFinished,
    /// A result was classified.
    Classified,
    /// Read-back saw the crate on the registry.
    Visible,
    /// Read-back timed out without seeing the crate.
    Missing,
    /// The run is waiting (rate limit, index lag).
    Waiting,
    /// The crate was not attempted because a dependency did not succeed.
    Skipped,
    /// The run ended.
    Finished,
    /// A version was yanked (the reason is in `detail`).
    Yanked,
    /// The release was tagged in git (the tag is in `detail`, the version in `version`).
    Tagged,
    /// A timing note (what took how long is in `detail`), written to attribute wall time. It
    /// records no state change and nothing reads it back; `ts` is when the note was written,
    /// the offsets in `detail` say when the phase happened.
    Phase,
    /// An artifact (`crate` holds its name; no version) was hashed locally and equals its declaration.
    ArtifactVerified,
    /// An artifact upload is about to start (written before the upload, like `UploadStarted`).
    ArtifactUploadStarted,
    /// An artifact upload returned.
    ArtifactUploadFinished,
    /// Read-back served the declared bytes (or a resume found them there, put by this commit).
    ArtifactVisible,
    /// Something is in the way (a name that exists, a partial asset, a public release): the run
    /// stops for a person, and nothing was changed.
    ArtifactHeld,
    /// An artifact failed (a local hash that differs, a refused upload, a read-back that differs).
    ArtifactFailed,
    /// An image's tag now points at the declared digest (read back), the user-visible commit point.
    ArtifactPromoted,
}

/// One ledger line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// UTC timestamp text supplied by the caller.
    pub ts: String,
    /// Run identifier.
    pub run: String,
    /// Full commit SHA the run publishes from.
    pub sha: String,
    /// Crate name, when the event concerns one.
    #[serde(rename = "crate", default, skip_serializing_if = "Option::is_none")]
    pub crate_name: Option<String>,
    /// Crate version, when the event concerns one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The kind of event.
    pub event: EventKind,
    /// Free text: reason, class, plan fingerprint.
    #[serde(default)]
    pub detail: String,
}

/// Ledger failures.
#[derive(Debug)]
pub enum LedgerError {
    /// The file system refused.
    Io(io::Error),
    /// Another process holds the ledger's lock; the lock file is named.
    Locked(PathBuf),
    /// A line other than a torn final line is not a valid event.
    Corrupt {
        /// 1-based line number.
        line: usize,
        /// The parse error text.
        why: String,
    },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "ledger I/O: {e}"),
            Self::Corrupt { line, why } => write!(f, "ledger line {line} is corrupt: {why}"),
            Self::Locked(path) => write!(
                f,
                "another releaseant run is using this ledger (lock held on {}); wait for it to end",
                path.display()
            ),
        }
    }
}

impl std::error::Error for LedgerError {}

impl From<io::Error> for LedgerError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// The one-writer lock of a ledger: an operating-system lock on `<ledger>.lock`, held while this
/// value lives. The system releases it when the process ends, however it ends, so a crash leaves
/// nothing to clean up; the empty lock file stays and is reused.
///
/// A command that writes a ledger takes this **before** [`Ledger::open`], which drops a torn final
/// line: without the lock that line can be another run's write still in progress. [`Ledger`] does not
/// take it by itself (one run opens the same ledger more than once), so a program that uses the
/// library takes it too.
#[derive(Debug)]
pub struct LedgerLock {
    _file: File,
}

impl LedgerLock {
    /// Take the lock of the ledger at `ledger`, without waiting.
    ///
    /// # Errors
    /// [`LedgerError::Locked`] if it is held, or an I/O error.
    pub fn acquire(ledger: &Path) -> Result<Self, LedgerError> {
        if let Some(parent) = ledger.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let mut name = ledger.as_os_str().to_owned();
        name.push(".lock");
        let path = PathBuf::from(name);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(LedgerError::Locked(path)),
            Err(TryLockError::Error(e)) => Err(LedgerError::Io(e)),
        }
    }
}

/// Called with each event after it has been written and synced (progress display only).
pub type Observer = Rc<dyn Fn(&Event)>;

/// An open ledger file.
pub struct Ledger {
    path: PathBuf,
    torn_bytes_dropped: usize,
    observer: Option<Observer>,
}

impl fmt::Debug for Ledger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ledger")
            .field("path", &self.path)
            .field("torn_bytes_dropped", &self.torn_bytes_dropped)
            .finish_non_exhaustive()
    }
}

impl Ledger {
    /// Open (creating if needed) the ledger at `path`.
    ///
    /// A final line without a newline is a write the crash interrupted. Its event was never
    /// completed, and events are written before their actions, so the action it announced never
    /// started: the partial line is dropped (its size is reported by [`Self::torn_bytes_dropped`]).
    ///
    /// # Errors
    /// I/O errors, or [`LedgerError::Corrupt`] if a complete line is not a valid event.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, LedgerError> {
        let path = path.into();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let mut dropped = 0;
        if path.exists() {
            let bytes = fs::read(&path)?;
            if !bytes.is_empty() && bytes.last() != Some(&b'\n') {
                let keep = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
                dropped = bytes.len() - keep;
                let f = OpenOptions::new().write(true).open(&path)?;
                f.set_len(keep as u64)?;
                f.sync_all()?;
            }
        } else {
            File::create(&path)?.sync_all()?;
        }
        let ledger = Self {
            path,
            torn_bytes_dropped: dropped,
            observer: None,
        };
        ledger.read()?; // refuse to append to a ledger that is already corrupt
        Ok(ledger)
    }

    /// Have `observer` told of every event appended from now on, after it is on disk. The ledger is
    /// unchanged by it: an observer cannot fail an append or alter what was written.
    #[must_use]
    pub fn observed_by(mut self, observer: Observer) -> Self {
        self.observer = Some(observer);
        self
    }

    /// Bytes of a torn final line removed by [`Self::open`].
    #[must_use]
    pub fn torn_bytes_dropped(&self) -> usize {
        self.torn_bytes_dropped
    }

    /// The ledger path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one event and sync it to disk before returning.
    ///
    /// # Errors
    /// I/O errors.
    pub fn append(&self, event: &Event) -> Result<(), LedgerError> {
        let mut line = serde_json::to_string(event).expect("an Event always serializes");
        line.push('\n');
        let mut f = OpenOptions::new().append(true).open(&self.path)?;
        f.write_all(line.as_bytes())?;
        f.sync_data()?;
        if let Some(observe) = &self.observer {
            observe(event);
        }
        Ok(())
    }

    /// Read every event.
    ///
    /// # Errors
    /// I/O errors, or [`LedgerError::Corrupt`] naming the first invalid line.
    pub fn read(&self) -> Result<Vec<Event>, LedgerError> {
        let text = fs::read_to_string(&self.path)?;
        let mut events = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let event = serde_json::from_str(line).map_err(|e| LedgerError::Corrupt {
                line: i + 1,
                why: e.to_string(),
            })?;
            events.push(event);
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: EventKind, krate: &str) -> Event {
        Event {
            ts: "2026-10-24T00:00:00Z".into(),
            run: "r1".into(),
            sha: "a".repeat(40),
            crate_name: Some(krate.into()),
            version: Some("1.0.0".into()),
            event: kind,
            detail: String::new(),
        }
    }

    // The compatibility promise of docs/REFERENCE.md: every event name ever written still reads, a
    // field a later release adds is ignored, and the reference lists each name.
    #[test]
    fn every_documented_event_name_still_reads() {
        let names = "planned verified exception upload_started upload_finished classified visible missing             waiting skipped finished yanked tagged phase artifact_verified artifact_upload_started             artifact_upload_finished artifact_visible artifact_held artifact_failed artifact_promoted";
        let reference = include_str!("../docs/REFERENCE.md");
        for name in names.split_whitespace() {
            let line =
                format!(r#"{{"ts":"t","run":"r","sha":"s","event":"{name}","added_later":1}}"#);
            let event: Event =
                serde_json::from_str(&line).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(serde_json::to_value(event.event).unwrap(), name);
            assert!(
                reference.contains(&format!("`{name}`")),
                "{name} undocumented"
            );
        }
    }

    // T16: round trip, torn last line tolerated, corrupt middle line is an error.
    #[test]
    fn round_trip_and_torn_tail_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/ledger.jsonl");
        let l = Ledger::open(&path).unwrap();
        l.append(&ev(EventKind::Planned, "a")).unwrap();
        l.append(&ev(EventKind::UploadStarted, "a")).unwrap();
        // Simulate a crash mid-write of the third line.
        let mut f = OpenOptions::new().append(true).open(&path).unwrap();
        f.write_all(br#"{"ts":"x","run":"r1","sha":"abc","cra"#)
            .unwrap();
        drop(f);

        let l = Ledger::open(&path).unwrap();
        assert!(l.torn_bytes_dropped() > 0);
        assert_eq!(l.read().unwrap().len(), 2);
        // The ledger stays appendable and readable after the repair.
        l.append(&ev(EventKind::Visible, "a")).unwrap();
        let kinds: Vec<_> = l.read().unwrap().iter().map(|e| e.event).collect();
        assert_eq!(
            kinds,
            [
                EventKind::Planned,
                EventKind::UploadStarted,
                EventKind::Visible
            ]
        );
    }

    #[test]
    fn corrupt_complete_line_is_an_error_naming_the_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ledger.jsonl");
        let l = Ledger::open(&path).unwrap();
        l.append(&ev(EventKind::Planned, "a")).unwrap();
        let mut f = OpenOptions::new().append(true).open(&path).unwrap();
        f.write_all(b"this is not json\n").unwrap();
        drop(f);
        l.append(&ev(EventKind::Planned, "b")).unwrap();
        match Ledger::open(&path) {
            Err(LedgerError::Corrupt { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected Corrupt at line 2, got {other:?}"),
        }
    }
}
