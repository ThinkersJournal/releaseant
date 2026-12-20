## C9-3, lagging-index tests, row 2 mutation record, test fix, DESIGN.md

- **C9-3 (kill before cargo prints `Uploaded`)**: `docs/rehearsal/c9-3.sh`, `kill-before-uploaded.py/.cmd`, `docs/R5-LIVE.md` 15(d), `docs/C9-RUNBOOK.md` (a2), ROADMAP C9 row. Results as observed (PM run 2026-12-20, 0.1.14): marker `KILLED-BEFORE-UPLOADED after 0.300s`, ledger ended at `upload_started`, readback showed core present 3 times, resume classified `already-published`, `finished complete`, exit 0, no second upload. One run, one delay: outcome "core absent after the kill" was not observed.
- **Real ledger as a test**: `tests/fixtures/ledger_killed_before_uploaded_20261220.jsonl` + `c9_ledger` test.
- **Lagging index, fake registry only (no claim about crates.io)**: two tests in `src/run.rs`. Known-bad controls applied by hand, not cargo-mutants: read_back returning Visible instead of Missing fails both; `ours()` ignoring UploadStarted fails the catch-up test (the other test never reaches `ours()`).
- **`tests/deadline_cli.rs`** builds its own git fixture: it read `.git` of the source tree, which fails in cargo-mutants' copy (baseline failure of the row 2 runs).
- **`docs/DESIGN.md`**: `plan --exact` line says built in 0.1.1.
- **Row 2 `docs/MUTATION.md`**: <fill from mut-out: verify 13/13 caught; cli, artifacts_cmd by mutant name>.

Local gate on 85d2b80e: fmt, doc -D warnings, clippy -D warnings, +1.89 check --locked, `cargo test --no-fail-fast` (256 lib tests + all integration targets, 0 failed): all exit 0.
Changelog fragment: `changelog.d/c9-3.md`. No version edits.

— lane: releaseant

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01GBJZTJsJC5Qv3h9qAuXbBY
