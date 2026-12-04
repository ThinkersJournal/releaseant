kind: subprocess time limits, tokens kept from verification, `plan --exact`, reference docs
---
- When the run stops on a held version, the stop and its ledger line now say whether the registry's `.crate` is byte-identical to the package of the commit. It still stops either way. New provided method `Registry::packaged_checksum`.
- `src/lib.rs` now says which modules are supported for library use and which are the command's own machinery; the crate forbids `unsafe` and warns on missing docs. New `examples/plan_order.rs`.
- `plan --exact` packages the commit and takes the dependency edges from the packaged manifests. Where they differ from the usual rule it prints the difference, orders by the packaged edges and exits 1.
- New `docs/REFERENCE.md`, shipped in the package: exit statuses, ledger fields and events, what stays compatible, upgrade notes. A test in `src/ledger.rs` reads every documented event name.
- The `--crates-only` help no longer says the mixed release is not wired, two out-of-date items in `docs/ADOPTION.md` are corrected, and the README covers `[[artifact]]` and `cite-update`.
- Every `git`, `gh`, `crane` and `cargo` subprocess now gets no input and has a time limit (600, 1800, 3600 and 7200 seconds; `RELEASEANT_<TOOL>_TIMEOUT_SECS` changes one), after which it and its descendants are killed. Before, a hung process or a password prompt held the run for ever. A `cargo publish` killed at the limit is an unknown result: the run stops and a resume asks the index first. `git` and `gh` are told not to prompt; an `ssh` passphrase prompt is only ended by the limit.
  
  Verified on Windows: `tests/deadline_cli.rs` failed before the fix (the run lasted as long as the hung fake cargo, 41s, and a limit of `0` was accepted) and passes after. Killing of descendants is not asserted by a test.
- `CARGO_REGISTRY_TOKEN` and `CARGO_REGISTRIES_<NAME>_TOKEN` are no longer passed to the verification build or the consumer check. `cargo publish`'s own build before upload still has them, as does anything that can read the credentials file. `SECURITY.md` now says what a run trusts and executes.
  
  Verified: `tests/token_env_cli.rs` failed before the fix (the build script saw the dummy token) and passes after, with a canary variable as its control.
- Fixed a defect found while writing the registry rehearsal runbook: `yank` refused a version that had been resumed after a kill. It now accepts a version that a resume recorded as `already-published` after an upload from the same commit. Before, a run killed between the upload and its read-back left a version the tool would not yank. Verified: the new test in `src/yank.rs` failed before the fix.
- A Linux first-user trial; the README names the Linux build prerequisites and the demo script no longer points at a missing file.
