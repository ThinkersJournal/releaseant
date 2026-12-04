kind: subprocess time limits and no interactive prompts
---
Every `git`, `gh`, `crane` and `cargo` subprocess now gets no input and has a time limit (600, 1800, 3600 and 7200 seconds; `RELEASEANT_<TOOL>_TIMEOUT_SECS` changes one), after which it and its descendants are killed. Before, a hung process or a password prompt held the run for ever. A `cargo publish` killed at the limit is an unknown result: the run stops and a resume asks the index first. `git` and `gh` are told not to prompt; an `ssh` passphrase prompt is only ended by the limit.

Verified on Windows: `tests/deadline_cli.rs` failed before the fix (the run lasted as long as the hung fake cargo, 41s, and a limit of `0` was accepted) and passes after. Killing of descendants is not asserted by a test.
