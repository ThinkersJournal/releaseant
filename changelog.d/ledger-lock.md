kind: **BREAKING**: one writer per ledger; minimum Rust is 1.89
---
`publish` and `yank` now take an operating-system lock on `<ledger>.lock` and hold it to the end of the command; a second run on the same ledger stops with exit status 2 before it reads or writes the ledger. Without it two `--execute` runs were not refused, and opening a ledger drops a torn last line, which could be another run's write still in progress. New public `ledger::LedgerLock` and a `LedgerError::Locked` variant (breaking for an exhaustive `match`). The minimum Rust version rises from 1.88 to 1.89 (`std::fs::File::try_lock`). The lock does not cover another ledger or another machine. Also: ROADMAP rows C2 to C9 from the production-completeness read.

Verified: `tests/ledger_lock_cli.rs` failed before the fix (`publish` went past a held lock to the missing repository) and passes after, with the released lock as its positive control.
