# C2, C3, C4: test-to-claim audit and mutation pass

Run 2026-12-16 at `origin/main` `2534691` (0.1.7), local, Windows, `cargo test --locked` of one test target per mutation.
No registry, no network, no token: the child processes the tests spawn get an empty `CARGO_HOME` and no token variables,
and the shell running the mutations had none set (read before the run).

| Claim | Test that guards it | Mutation (one line, compiles) | Result |
|---|---|---|---|
| C2: a held ledger lock refuses `publish` and `yank` before the ledger is read (`src/ledger.rs`) | `tests/ledger_lock_cli.rs` `a_held_ledger_refuses_publish_and_yank_and_leaves_it_untouched` | `match file.try_lock()` became `match Ok::<(), TryLockError>(())` (the lock never refuses) | caught: that test failed |
| C4: the verification build sees no registry token (`src/cargo.rs` `without_registry_tokens`) | `tests/token_env_cli.rs` `a_build_script_in_the_verification_build_sees_no_registry_token` | `hide_tokens: true` became `false` | caught: that test failed |
| C3: a hanging subprocess is killed at its deadline (`src/proc.rs`) | `tests/deadline_cli.rs` `a_hanging_cargo_is_killed_at_the_deadline` | the deadline test never true (`if false && ...`) | caught: that test failed |
| C3: `git` is told never to prompt (`src/proc.rs`) | `proc::tests::the_child_is_told_never_to_prompt` | `GIT_TERMINAL_PROMPT` set to `"1"` | caught: that test failed |

Each mutation was applied with an exact-one-match assertion on its anchor and restored afterwards (the tree was clean after).
First attempt: three of the four runs hit my 300 s limit and were not counted; they were repeated with 900 s and each then
failed its named test. A timeout is not a catch, and none is claimed.

**Not covered by this pass:** the token being absent from the upload step's own environment (it must be present there),
the lock on a platform other than Windows, and a deadline on `gh` and `crane` (only `cargo` and `git` were mutated). The
grandchild-kill test (`killing_the_tree_ends_a_grandchild_too`) was not mutated.
