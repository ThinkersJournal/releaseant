kind: docs, tests and lock file; no behaviour change
---
- Test that a timed-out command's grandchildren are killed on Unix. `HANDOFF.md`, a working note, is no longer tracked. Recorded the PM's C9 run on crates.io: a kill between upload and read-back resumed without a second upload (`docs/R5-LIVE.md` section 15; that run's ledger is now a test fixture); a lagging index and a transient failure stay UNMEASURED. `Cargo.lock` takes serde_json 1.0.157 (RUSTSEC-2026-0649/0650).
