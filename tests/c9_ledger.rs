//! The ledger a real run left when it was killed between upload and read-back (ROADMAP C9,
//! docs/R5-LIVE.md section 15). A later release must still read it (docs/REFERENCE.md).

use releaseant::ledger::{EventKind, Ledger};

#[test]
fn the_ledger_of_a_real_killed_upload_ends_at_upload_started() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.jsonl");
    // A checkout may turn the line endings into CRLF; the ledger reads both.
    std::fs::write(
        &path,
        include_str!("fixtures/ledger_killed_after_upload_20261207.jsonl"),
    )
    .unwrap();
    let events = Ledger::open(&path).unwrap().read().unwrap();
    let last = events.last().unwrap();
    assert_eq!(last.event, EventKind::UploadStarted);
    assert_eq!(
        last.crate_name.as_deref(),
        Some("releaseant-rehearsal-core")
    );
    assert_eq!(last.version.as_deref(), Some("0.0.4"));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e.event, EventKind::UploadFinished | EventKind::Visible))
    );
}

/// The ledger of the 2026-12-20 run (docs/R5-LIVE.md section 15 (d)): cargo was killed 300 ms after it
/// printed `Uploading`, never printing `Uploaded`. The request had landed anyway; the resume classified
/// the crate `already-published` and the run finished complete.
#[test]
fn the_ledger_of_a_kill_before_uploaded_resumes_as_already_published() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.jsonl");
    std::fs::write(
        &path,
        include_str!("fixtures/ledger_killed_before_uploaded_20261220.jsonl"),
    )
    .unwrap();
    let events = Ledger::open(&path).unwrap().read().unwrap();
    let first = events
        .iter()
        .find(|e| e.event == EventKind::UploadStarted)
        .unwrap()
        .run
        .clone();
    let core: Vec<_> = events
        .iter()
        .filter(|e| e.crate_name.as_deref() == Some("releaseant-rehearsal-core") && e.run == first)
        .map(|e| e.event)
        .collect();
    // The killed run ends at `upload_started`; nothing of it says the upload finished or was read back.
    assert_eq!(*core.last().unwrap(), EventKind::UploadStarted);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e.event, EventKind::UploadFinished | EventKind::Visible))
    );
    // The resume found the crate on the registry and uploaded nothing.
    let resumed = events
        .iter()
        .find(|e| e.event == EventKind::Classified)
        .unwrap();
    assert_eq!(resumed.detail, "already-published");
    assert_ne!(resumed.run, first, "the resume is a second run");
    let finished = events
        .iter()
        .find(|e| e.event == EventKind::Finished)
        .unwrap();
    assert_eq!(finished.detail, "complete");
    assert_eq!(finished.run, resumed.run);
    // The version was yanked afterwards, and the ledger says so last.
    assert_eq!(events.last().unwrap().event, EventKind::Yanked);
    assert_eq!(
        events
            .iter()
            .filter(|e| e.event == EventKind::UploadStarted)
            .count(),
        1,
        "the crate was not uploaded a second time"
    );
}
