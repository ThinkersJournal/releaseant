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
