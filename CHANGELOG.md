# Changelog

## 0.1.20 — Docs and tests

The README says where to install from before the first command and where the demo workspace and the ledger are explained, defines "set" and `HELD` where they are used, names the exit status of the not-the-tip refusal (2), says when `.releaseant/` may be removed, and where `examples/make-demo.sh` is. The `--reuse-verified-hours` conversion is its own function with a test: 0 is no window, other values are that many hours.

## 0.1.19 — Tests

`--crates-only` is pinned by a test that says so: a real run on a commit with a declared artifact publishes the crate once, stages no artifact, leaves the forge untouched and makes no tag. Before, only an unrelated held-ledger test failed when `--crates-only` stopped skipping the artifacts.

## 0.1.18 — Tests

A test pins the two flag defaults the README states as numbers: `--reuse-verified-hours` 12 and `--retry-pause` 120. Changing either to 24 or 60 left every test green before; now it fails by name.

## 0.1.17 — Tests and dependencies

Test: `tests/mixed_fake_crane.rs` drives `Mixed::after_crates` with a declared image and a fake `crane` (`$CRANE`) that reports the digest absent; promotion must fail. `docs/MUTATION.md` records the cargo-mutants result for that function. Dependencies (Cargo.lock only, all transitive): block-buffer 0.12.3, cc 1.15.0, libc 0.2.192, openssl 0.10.83, openssl-sys 0.9.119, rustix 1.1.7.

## 0.1.16 — Tests and a test seam

New: `$RELEASEANT_INDEX_URL` points the crates index lookups at `http://127.0.0.1:<port>` or `http://localhost:<port>` (any other value is ignored; a run under it prints one `note:` line on stderr); `docs/REFERENCE.md` lists it with `$CARGO`, `$GH` and `$CRANE`. Tests: a whole `publish` through the real binary with a fake `cargo`, a loopback index, a bare `origin` and a fake `gh` (`tests/publish_e2e.rs`, `tests/support/`), the artifact steps of a mixed release against a fake `gh` (`tests/mixed_fake_gh.rs`), an executed `--artifacts-only` release (`tests/artifacts_cli.rs`), and unit tests of the name, Rust-version and read-back checks in `src/cli.rs`. `docs/MUTATION.md` records the mutation runs of `verify.rs`, `cli.rs` and `artifacts_cmd.rs` by mutant name. `docs/A5-REHEARSAL-2-PREP.md`: the commands and expected outputs for the next Docker Hub rehearsal.

## 0.1.15 — C9 item 3 recorded

Docs and tests only. `docs/R5-LIVE.md` section 15 (d) records the PM-run kill before cargo prints `Uploaded` (2026-12-20, `releaseant-rehearsal-core` 0.0.5, throwaway): the request had landed, the resume classified `already-published`, nothing was uploaded twice; the other outcome was not observed. New: `docs/rehearsal/c9-3.sh` (dry run unless `C9_EXECUTE=1`) and the `kill-before-uploaded` wrapper, `docs/C9-RUNBOOK.md` section (a2), the real ledger as `tests/fixtures/ledger_killed_before_uploaded_20261220.jsonl` with a test in `tests/c9_ledger.rs`, and the ROADMAP C9 row text (macOS stranger trial blocked on a person on macOS). Also: two tests of a lagging index against the fake registry (`src/run.rs`); `tests/deadline_cli.rs` builds its own git fixture so it runs in a copy without `.git`; `docs/MUTATION.md` (mutation run results by mutant name for `verify.rs` and `artifacts_cmd.rs`); `docs/DESIGN.md` says `plan --exact` is built (0.1.1).

## 0.1.14 — CI timeouts, yank CLI tests, tar 0.4.47

CI: every job in `ci.yml` has `timeout-minutes: 45`. Run 50036280871 (main e6b92a3) failed on `examples (macos-latest)` cancelled after 17m40s with no runner assigned (`runner_id` 0, no steps, no log), so the cause was the runner queue, not this code; the timeout bounds a job that hangs once it starts. Tests: `tests/yank_cli.rs` runs the real binary through the `yank` dry run, `--execute` success and failure, each refusal with its exact stderr line and exit status 2, against a fake `$CARGO` and an empty `CARGO_HOME` (no real yank is possible). Dependency: `tar` 0.4.46 to 0.4.47. A negative control: with the dry-run branch inverted in `src/yank.rs` the new tests fail.

## 0.1.13 — CI

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## 0.1.12 — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## 0.1.11 — CI: portfolio check re-pinned to coderipper 0.52.4

ci.yml portfolio.yml pin moved to v0.52.4 (2cd65692, the annotated tag peeled; ls-remote read 2026-12-16). Advisory job only; the job log must print `installed: coderipper-0.52.3`.

## 0.1.10 — Docs: CI portfolio check re-pinned to coderipper 0.52.0, stale trial-count remark fixed

The advisory `portfolio` job now calls coderipper's reusable workflow at `ccde62b9` (0.52.0; WSP-013 inverted, so an absent `docs/PATENT-SWEEP.md` is clean; this repo has none) instead of `467fd259`. `docs/PUBLISH-PLAN.md` no longer says the README count is behind. Verified: the workflow file exists at the new SHA on coderipper; CI run on the PR.

## 0.1.9 — docs: README trial count corrected to the ten recorded runs

The README said four fresh-eyes trials (4 of 4 passed, all on Windows). `docs/PUBLISH-PLAN.md` holds ten recorded runs (nine Windows, one Linux container); it now has an index of them, and the README states that count. Verified: `cargo test --test readme`.

## 0.1.8 — docs: consumer-wall plan, Trusted Publishing note, C2-C4 audit, sixth README trial

New `docs/CONSUMER-WALL.md` (plan only: what fuel and baracuda still need to drop their publish loops), `docs/TRUSTED-PUBLISHING.md` (design only), `docs/C2-C4-AUDIT.md` (each of four claims mutated once; each named test failed). The sixth fresh-eyes trial of the packaged README (0.1.5) is recorded in `docs/PUBLISH-PLAN.md`; the README now gives the exit status of `plan --sha main` and both measured build times. Verified: `cargo test --test readme` passes (12 tests), as does the audit's mutation pass; no source file changed.

## 0.1.7 — docs: census written back, stale trial line fixed, lockfile refreshed

`docs/ADOPTION.md` open item 1 now carries the 2026-12-15 metadata census re-run (fuel, baracuda; `plan` only). `docs/PUBLISH-PLAN.md` no longer says a Linux stranger was never tried. `Cargo.lock` moves six transitive packages to their newest versions (`cc`, `find-msvc-tools`, `indexmap`, `openssl-macros`, `tar`, `zlib-rs`; `syn` 2.0.119 dropped). Verified: fmt, clippy `-D warnings`, `cargo +1.89 check --locked`, and the full `cargo test` all green.

## 0.1.6 — Docs only: patent records moved out of the public repo; ROADMAP text corrected

- The sweep records and the re-sweep plan (two files under `docs/`) are removed from this repository: the records are private (CireSnave, 2026-12-13). Patent numbers are gone from older entries below, and ROADMAP R6 and `docs/PUBLISH-PLAN.md` now say only that the re-sweeps were done.
- ROADMAP R5 records which hand-written publish loops are retired (read at fuel `origin/main` 0576f56 and baracuda `origin/main` dfeae9a); R7 and R9 no longer say a Linux stranger is untried or that the artifact stage is not reachable from the CLI.

## 0.1.5 — dependencies updated; serde moved off yanked 1.0.229

`serde` 1.0.229 has been yanked, so the minimum is now 1.0.230. The other dependencies are updated to their newest
releases, with these manifest minimums raised: `clap` 4.6.10, `flate2` 1.1.11, `serde_json` 1.0.157, `sha2` 0.11.3,
`toml` 1.2.3, `ureq` 3.6.0. `Cargo.lock` is refreshed to match. No source changes; the minimum Rust version stays 1.89.

## 0.1.4 — CI action pins

`actions/checkout` pinned to v7.0.1 and `actions/upload-artifact` to v7.0.2, which run on Node 24 (the previous pins targeted the deprecated Node 20); `cargo-deny-action` pinned to v2.1.5.

## 0.1.3 — verify --only, and a hint for compiler wrapper failures

`releaseant verify --only NAME` (repeatable) builds just the named crates. A cargo failure with `os error 206` now says that a compiler wrapper may be the cause and how to run without it (ROADMAP C10, C11).

## 0.1.2 — docs, tests and lock file; no behaviour change

- Test that a timed-out command's grandchildren are killed on Unix. `HANDOFF.md`, a working note, is no longer tracked. Recorded the PM's C9 run on crates.io: a kill between upload and read-back resumed without a second upload (`docs/R5-LIVE.md` section 15; that run's ledger is now a test fixture); a lagging index and a transient failure stay UNMEASURED. `Cargo.lock` takes serde_json 1.0.157 (RUSTSEC-2026-0649/0650).

## 0.1.1 — subprocess time limits, tokens kept from verification, `plan --exact`, reference docs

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

## 0.1.0 — **BREAKING**: one writer per ledger; minimum Rust is 1.89

`publish` and `yank` now take an operating-system lock on `<ledger>.lock` and hold it to the end of the command; a second run on the same ledger stops with exit status 2 before it reads or writes the ledger. Without it two `--execute` runs were not refused, and opening a ledger drops a torn last line, which could be another run's write still in progress. New public `ledger::LedgerLock` and a `LedgerError::Locked` variant (breaking for an exhaustive `match`). The minimum Rust version rises from 1.88 to 1.89 (`std::fs::File::try_lock`). The lock does not cover another ledger or another machine. Also: ROADMAP rows C2 to C9 from the production-completeness read.

Verified: `tests/ledger_lock_cli.rs` failed before the fix (`publish` went past a held lock to the missing repository) and passes after, with the released lock as its positive control.

## 0.0.99 — docs: R5-LIVE section 14, the publishes of 2026-11-28 to 2026-11-29

`docs/R5-LIVE.md` section 14: what `publish_repo.py` did for baracuda alpha.242 (a burst of 30, fifteen 429s and the first logged `server error: retry in 60s`), fuel 0.63.0 (a burst of 30), AOCL 0.6.4 (29 crates, no 429) and twelve smaller publishes, read whole from the 15 surviving logs. No registry was read; overwritten runs are named as not read. Read-only: no registry write, no code change.

## 0.0.98 — docs: R5-LIVE section 13, the publishes of 2026-11-26 22:54Z to 2026-11-28 00:27Z

`docs/R5-LIVE.md` section 13: what `publish_repo.py` did for fuel 0.58.0 and 0.58.3, baracuda alpha.217 (a burst of 17), AOCL 0.2.5, vulkane 0.30.x, Unpopped, onemkl and eleven small publishes, read from the logs and a 421-name registry pass with 0 read failures; and the tool's five changes that night read from the portfolio history. Read-only: no registry write, no code change.

## 0.0.97 — untrack a stray compiled Python file

Stop tracking `tools/__pycache__/cite-selftest.cpython-315.pyc`, which slipped into the cite-update merge, and ignore `__pycache__/` and `*.pyc`. Verified: `git ls-files | grep pycache` is empty on the branch.

## 0.0.96 — Added: `releaseant cite-update`, the X.Y citation update for a minor bump (red-first test, self-test on vulkane, fireline, KISS)

After a minor (or pre-1.0 breaking) bump is published and read back, `releaseant cite-update --root <tree> --old X.Y --new X.Y --served <version the registry served before the bump>` lists every place that still cites the old `X.Y` of the project's own crates and prints the edit as a unified diff (`--patch-out FILE` also writes it; `--apply` rewrites a worktree; the default changes nothing). It exists because the vulkane 0.26 -> 0.27 and 0.27 -> 0.28 bumps each needed the same hand edit (README x4, three `//!` examples, `vulkane_derive/README.md`, own-crate requirements), recorded as three hand updates in `.lane-state/stamp-hand-updates.md`, and a stamp-time edit was reverted once because the harness self-test compares with the SERVED version: the tool is for publish time, after the read-back, and does not run at the stamp.

Citation shapes: a requirement on an own crate (`name = "X.Y"`, `version = "X.Y"` on a line naming an own crate or in its `[dependencies.name]` table, `^`/`~` kept), `name@X.Y`, `docs.rs/name/X.Y`, in `Cargo.toml`, Markdown and Rust doc comments (`//!`, `///`); code string literals and other projects' crates (`tree-sitter = "0.27"`) are not touched. Refused and listed: `CHANGELOG*`, `changelog.d/`, `docs/design/`, a Markdown quote, a line that narrates (`was`, `previously`, `->`), a range or `=` requirement, a pin to a patch version (that is `tools/stamp-extra.txt`'s). Exit 3, nothing written: the served version's X.Y is not `--old`, or no crate of the tree is at `--new`. CRLF is kept; files are listed by `git ls-files` when the root is a git tree, else by a directory walk and the output says which.

Verified: `tests/cite_cli.rs` (7 tests) written first and run against the tree without the subcommand (7 of 7 failed: `unrecognized subcommand`), then passing; its fixture is vulkane's 0.27.2 -> 0.28.0 file list plus a CHANGELOG, `changelog.d` and `docs/design` line citing 0.27 that must stay untouched. Self-test `tools/cite-selftest.py` on `git archive origin/main` copies: vulkane c49e9b67 (real state, still at 0.27 in 8 places): 5 files, README x4 + lib.rs + naga.rs + shaderc.rs + vulkane_derive/README.md, matching the hand list; fireline 100f490d (pretend 0.10 -> 0.11): the one `~0.10` tilde requirement in crates/synth; fishstringer 740264da (0.8 -> 0.9) and KISS e628c966 (0.24 -> 0.25): 0 edits, and a grep of origin/main finds no other dependency-shaped citation of those X.Y (KISS cites `kiss-conformance 0.24.0` in prose in docs/dtype-completeness-audit.md; prose is not a citation shape and is not touched).

Also in this change (docs only): `docs/R5-LIVE.md` section 12 (the publishes from 15:20Z: baracuda alpha.211 with every sleep, fuel 0.56.1 and the 0.57.0 that stopped at 12 of 40 and finished in a second run, onemkl 0.4.2 to 0.4.4, vulkane 0.28.0, fireline 0.10.0, fishstringer 0.8.0, Unpopped 0.59.1, json-mcp-server 0.3.8, and AOCL 0.2.4 after a refusal), read from the PM's tool logs and the registry; new findings for the owner of `publish_repo.py`: a failed registry read is counted as "not published", and a `q=` name search is not an enumeration (it missed two of vulkane's 15 crates).

## 0.0.95 — docs: R5-LIVE section 11 (the 2026-11-26 publishes, read from the tool logs and the registry)

`docs/R5-LIVE.md` section 11 records the publishes of 2026-11-26 as the PM's `publish_repo.py` and the hand scripts ran them (not releaseant): unpopped 0.57.0 to 0.58.5, fireline 0.8.0 and 0.9.0 (the 0.8.0 root crate), fishstringer 0.6.0 and 0.7.0, synapse rc.269 and rc.270, the eleven-repo batch (60 crates, one 429 run in mlmf, tag step failed in all eleven while the run said published), onemkl 0.3.11, baracuda alpha.197 to alpha.210 (five 70-crate runs, 85 measured 429 sleeps, the shared one-a-minute limit seen across repos and tools), vulkane 0.27.0 and 0.27.1 (six first publishes), and onemkl 0.4.1 failing its dry run with nothing uploaded. Read from the lane-state logs and `GET crates.io/api/v1/crates/<name>/versions`; every number carries what it was read from, and what is unmeasured is listed. No code change.

## 0.0.94 — docs: retry pacing checked against the measured crates.io rate

`docs/R5-LIVE.md` section 10 gains a pacing check of `src/run.rs` against the rate measured on 2026-11-25 (server `Retry-After` plus 5 s is the right shape; the per-run `--max-wait` default of 3600 s is the number that is tight for a 70-crate workspace). `docs/ADOPTION.md` no longer says the rate is not measured. No code change.

Also: the `portfolio.yml` reusable-workflow pin in `.github/workflows/ci.yml` moves from dc45e36 to 467fd259d6d062cba4c5683d310f1a6f2b66e763 (coderipper#375, CODERIPPER_VERSION 0.48.1), as pm-ants asked.

## 0.0.93 — R5-LIVE section 10 (baracuda 70-crate publishes, first real 429)

Docs and one test. `docs/R5-LIVE.md` section 10 reads the five 2026-11-25 baracuda alpha.186/.188/.191/.193/.195 out files against the crates.io registry (70 of 70 present each, 227 crates after the opening bursts at about one per minute) and records the first verbatim 429 (alpha.186 first-run file, line 499), the opening bursts of 10 to 31 that fit a shared bucket of about 30 refilling at one a minute (a fit, not crates.io's published rule), and an out file overwritten by a restarted loop. Also a test and fixture (`tests/fixtures/rate_limited_live_20261125.txt`, `classify::tests::live_429_of_2026_11_25_yields_its_retry_after_time`): the live 429 line parses to its retry-after time (1795595354) with the existing parser, no source change; a shifted-date negative control moves the answer by 3600 s.

## 0.0.92 — R5-LIVE sections 8 and 9 (baracuda alpha.183 and onemkl 0.3.8 publishes)

Docs only. `docs/R5-LIVE.md` section 8 reads the PM's out file for the 14-crate baracuda 0.1.0-alpha.183 / 0.56.5 `cargo publish` (no header or footer in the file) against the crates.io registry (14 of 14 present, 17.6 s window, no 429) and the `v0.1.0-alpha.183` tag; section 9 does the same for the 2-crate onemkl 0.3.8 publish (long verify, no 429).

## 0.0.91 — CI: portfolio gate pin moved to dc45e36

Moved the `portfolio.yml` reusable-workflow pin in `.github/workflows/ci.yml` from c72a6e0 to dc45e3632ab9f471292458e5ccba5f375084a70a, as the PM asked. `url` is not in `Cargo.lock` (a positive control, `serde`, is), so RUSTSEC-2026-0592 needs no lock change. Verified by the diff only; the advisory result is read from CI by check name once the PR opens.

## 0.0.90 — Docs: R5-LIVE section 6, the httpant 0.9.0 publish

`docs/R5-LIVE.md` section 6 records the 2026-11-23 httpant 0.9.0 publish (4 crates). No ledger was kept, so it is labelled as reconstructed from the registry: creation times, sizes and checksums re-read from the crates.io API, the `v0.9.0` tag peeled with `git ls-remote`, and the PM's account of the run's tail kept separate and unverified.

## 0.0.89 — Changed

`src/categories.rs` re-fetched from `https://crates.io/api/v1/category_slugs` on 2026-11-22: 104 slugs, identical to the 2026-10-29 list. New test `the_list_matches_what_crates_io_serves_today` fetches the live list and fails, naming the added and removed slugs, when it drifts (negative control: deleting `accessibility` from the list made it fail with "added upstream [\"accessibility\"]"). ROADMAP R6 "Later" item 1.

## 0.0.88 — Changed

CI job `examples (ubuntu-latest, macos-latest)` installs the binary with `cargo install --path .` and runs `examples/make-demo.sh` plus `examples/hello.sh` on Linux and macOS (ROADMAP R7). Verified by the job's first run on the PR.

## 0.0.87 — `examples/make-demo.sh` ships in the package and builds the README demo workspace

The fifth fresh-eyes trial (no git identity) found the demo workspace had to be assembled by hand. `examples/make-demo.sh` writes it (manifests generated from the README blocks), commits with a repo-local identity only when none is set, and `examples/**` joins the package `include`. Verified by a new test in `tests/readme.rs` that runs it with no global git config, compares every manifest to the README and runs `plan` on the result.

## 0.0.86 — README and docs: the no-git-identity step and build time, from a fifth fresh-eyes trial

The README Hello now names the `git config` commands for a machine with no git identity (the trial hit "Author identity unknown") and gives a measured build time. `docs/PUBLISH-PLAN.md` records the fifth trial and ROADMAP R7 the open friction rows. Verified by `tests/readme.rs` (below).

## 0.0.85 — docs

README claim-to-command audit (pm-ants task, 2026-11-19): `tag --crate` now shows the `--sha` it requires, and the README says a run that changes the plan (`--exclude`, `--only`) at a commit that already has a ledger run is refused, with the two ways out. Verified by running the README hello-world and 20 further documented commands on a built 0.0.84 binary (dry runs only, empty CARGO_HOME, no token), and by the refusal and both workarounds on a fresh demo workspace.

EasyAnts card: `easyants-card.toml` at the repo root (format: easyants docs/CARD-FORMAT.md), with `examples/hello.sh`, the README hello-world commands that the audit ran; a test keeps the example equal to the README.

## 0.0.84 — Close slice A5 at 10 of 11 (docs only)

Close slice A5 at 10 of 11 in `docs/ARTIFACT-MEASUREMENTS.md`: the PM's 2026-11-19 read-only Docker Hub run (anonymous rate-limit headers 100 per 3600 s, no 429 seen, tag `a5-1` absent) is recorded with what it does and does not show, and step 11 is recorded as declined. Docs only; no code changed.

## 0.0.83 — Close the README claim gaps: agent trials said so, a Rust 1.88 CI job, CLI tests for readback and --tag-version

Docs and tests only, no behaviour change. The README no longer says "strangers' trials (4 of 4)": it says the four trials were by AI agents, not people, and that no outside human has tried it. New CI job `msrv (1.88)` runs `cargo check --all-targets --all-features --locked` on exactly the `rust-version` the README and Cargo.toml promise (passed locally on 1.88.0). New `tests/claim_gaps_cli.rs`, through the real binary: `readback` reads present for `releaseant` 0.0.0 (positive control) and ABSENT for a version nobody published; `publish --tag` refuses to guess when crates are at several versions, tags the chosen one with `--tag-version`, and says a run with `--exclude` is not tagged. `--allow-not-tip` was already covered by `tests/tip_cli.rs`. Verified: the new tests, fmt, clippy and doc pass locally.

## 0.0.82 — real crane check on a hosted runner

- CI: `runner-tests.yml` runs the real-crane check on `ubuntu-latest` (crane 0.22.1 installed from its release, sha256-pinned) instead of waiting for a self-hosted Windows runner; corrected three statements that hosted runners offer no Docker. The forge job is unchanged and still not running (the WSL runner has no `gh`). No Rust change.

## 0.0.80 — CI: move the CodeRipper portfolio workflow pin to 0.47.5

The advisory `portfolio` job in `ci.yml` now calls the shared workflow at coderipper `c72a6e03479d914de8ea8a73609ba73e93a0de92` (installs CodeRipper 0.47.5) instead of `b45eb41`. The repository has no `.coderipper.toml` and no old rule names in any file, so `tools/migrate-rule-ids.py --dry-run` finds nothing to rename (it exits 2: no config to read). No code change.

## 0.0.78 — clippy on Rust 1.100

- Fix: `cli::run` no longer carries `#[must_use]`; `ExitCode` is `#[must_use]` itself since Rust 1.100, so clippy `double_must_use` failed `-D warnings`. `cargo clippy --all-targets --all-features -- -D warnings` is clean on rustc 1.100.0 (it failed with exactly this one error before). No behaviour change.

## 0.0.77 — refresh the fragment tools (kit v3)

- CI/tooling: `tools/stamp-version.py` and `tools/check-fragment.py` refreshed from the portfolio kit (refactored after Codacy flagged the first copies: bandit subprocess, cyclomatic complexity); no change in behaviour. Verified on a scratch clone: `--dry-run` then a real stamp 0.0.76 to 99.99.99 changed `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`, and no 0.0.76 remained in any `Cargo.toml`; `check-fragment.py` ok. No Rust change.

## 0.0.76 — CHANGELOG fragments and the stamp script

- CI/tooling: adopted the portfolio fragment kit (CireSnave 2026-11-12, via the PM): a PR now adds one `changelog.d/<topic>.md` and never edits a version line; `tools/stamp-version.py` stamps the PM-allocated number at merge, and the `Changelog fragment` workflow runs `tools/check-fragment.py`. Verified: a throwaway fragment and `stamp-version.py 99.99.99 --dry-run` listed `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`; this entry was itself stamped by the script. No Rust change.

## 0.0.75

- Docs: `docs/ARTIFACT-MEASUREMENTS.md` A5 step 6 now records the manifest-hash command the PM reported (reported, not re-run). No Rust change.

## 0.0.74

- Fix: a crate's `verified` event is now recorded as soon as its build passes, not after the whole set has been built, so when a later crate fails the earlier crates that passed are kept and a retry within `--reuse-verified-hours` carries them over instead of building them again. The progress lines follow the same order (verifying, verified, verifying, verified). Failed builds record nothing.

## 0.0.73

- Docs: `docs/ADOPTION.md` status 2026-11-10: ReleaseAnt adopted for Fuel and Baracuda, the real runs so far, the Fuel 0.46.2 ledger reading with its control, and the verified-events gap. No Rust change.

## 0.0.72

- Docs: `docs/ARTIFACT-MEASUREMENTS.md` records the PM-run Docker Hub rehearsal (slice A5, runbook steps 1 to 9): digest-only and tag pushes and a silent tag move all succeed with `crane`, an unknown repository answers `MANIFEST_UNKNOWN` (not `NAME_UNKNOWN` or `UNAUTHORIZED`), and tags are mutable. 429 wording, a push that dies midway and our own code path against Hub are still unmeasured. No Rust change.

## 0.0.71

- CI/docs: `.github/workflows/runner-tests.yml` gains an inert `forge` job that runs `tests/forge_runner.rs` (feature `runner-tests`) against the private rehearsal repository on the self-hosted runner, with the same exactly-one-passed check and log upload as the crane job. Still gated on `RUNNER_TESTS_ENABLED`, no `pull_request` trigger, no secret named (the runner machine's own `gh` login is used). `docs/RUNNER-TESTS.md` says what the runner must provide. No Rust change.

## 0.0.70

- CLI slice 2b: a real `publish` of a commit that declares `[[artifact]]` is now the mixed release (no flag = crates and artifacts). `pipeline::publish` takes `CrateStepHooks` (`artifacts_cmd::Mixed`): the declarations are recorded and files and images staged before the first crate upload (a failure uploads nothing), images are promoted after every crate is read back (a failure is `Summary::after_crates` and the run is not a success), and with `--tag` the draft release is published only after the project tag is created and read back. It needs `--artifacts-dir`, `--tag` and a whole plan (no `--only`/`--exclude`), and refuses before anything runs otherwise; `--crates-only` leaves the artifacts alone. `release()` is split into reusable phase functions (behaviour unchanged). `refuse_unwired_mixed` is gone. Not run for real.

## 0.0.69

- CLI slice 2a: `publish --artifacts-only --artifacts-dir <dir>` stages and reads back the declared artifacts (files to a draft GitHub release through `GhForge`, images through crane, images tagged) with no crate step and no project tag; without `--execute` it prints the plan. The GitHub repository is derived from the crates' `repository` (`src/release_repo.rs`); `--artifacts-repo owner/name` fills a missing one and must equal a declared one; a missing, non-GitHub or conflicting `repository` is a named refusal, never a guess. New `--crates-only`; a real `publish` of a commit that declares `[[artifact]]` refuses unless `--crates-only` or `--artifacts-only` is given (the mixed release is slice 2b).
- Tests that spawn the binary (`tip_cli`, `ci_cli`, `artifacts_cli`) now run with an empty `CARGO_HOME` and no registry token variables, after a mutation check of a new test published a fixture crate (`zzart-one` 0.1.0, yanked) through the shared `CARGO_HOME` credentials.

## 0.0.68

- Artifacts slice A3: `GhForge` (`src/gh_forge.rs`), the real `stage::Forge` over `gh api` (`$GH`, else `gh` on the PATH): finds a release by LISTING (a draft is not returned by `releases/tags/<tag>`), remembers the id of a draft it created because the listing can miss it for a moment, refuses a stored asset name that differs from the requested one (GitHub turns spaces into dots), reads back by downloading and hashing the bytes, and undrafts after an annotated tag exists. `tests/forge_runner.rs` (feature `runner-tests`) runs the whole cycle against `ciresnave-bot/releaseant-artifact-rehearsal`. Measurements, dated, in `docs/ARTIFACT-MEASUREMENTS.md` (A3); size caps, 429 wording and the state a dropped upload leaves stay `UNVERIFIED`. Not reachable from `publish` yet.
- Fix: `Cargo::check` (the verification build of a packaged crate) now always passes `--target-dir <scratch>/target`. Left to the environment, a `CARGO_TARGET_DIR` (or `build.target-dir`) made every verification share one build cache, and a crate with the same name and version as an earlier different one could verify OK without being built from its own tarball. Measured: with `CARGO_TARGET_DIR` set, `pipeline::tests::a_crate_that_only_builds_from_the_tree_blocks_every_upload` failed in 3 of 4 full lib runs, with it unset 0 of 4 (the "known flake"); after the fix 0 of 4 with it set. `verify::tests::crate_that_only_builds_from_the_tree_fails_verification` now also asserts the build went into `<scratch>/target` (fails if the flag is dropped). Not shown: that hosted CI had `CARGO_TARGET_DIR` set when it flaked.

## 0.0.67

- `plan --check-externals` now also reports whether `crane` can be run (`$CRANE`, else the PATH) when `[[artifact]]` image artifacts are declared: a `crane` line with its version, or `MISSING EXTERNAL: crane (reason)` and a non-zero exit. New `Crane::from_env` and `Crane::version`. `release()` is still not reachable from `publish` (it needs the real forge, slice A3).

## 0.0.66

- Docs only: ROADMAP R9 and the status of `docs/ARTIFACTS-DESIGN.md` now say that artifacts slices A1, A2, A4 and A6 are built and merged (0.0.61 to 0.0.65) and that A3, A5 and the CLI wiring are open. No code change.

## 0.0.65

- Artifacts slice A6, part 2: the real-`crane` check against a real `registry:2` as a committed test, `tests/crane_runner.rs`, behind the new `runner-tests` cargo feature (not `#[ignore]`d; a missing Docker or `crane` is a failure with a message). `.github/workflows/runner-tests.yml` runs it on the self-hosted runner (push to main, schedule, manual dispatch only; no `pull_request` trigger, no secrets; inert until the repository variable `RUNNER_TESTS_ENABLED` is `true`); `runner-tests-detector.yml` goes red when no run has succeeded in 7 days. The hosted `cargo test` steps no longer pass `--all-features` (it would run the runner test without Docker; there was no other feature), clippy and doc still build everything. `docs/RUNNER-TESTS.md` says plainly that the runner lane is NOT running yet: no runner is registered for this repository, so no CI run has exercised the real-crane check. Nothing in the library changes.

## 0.0.64

- Artifacts slice A6, part 1 (`docs/ARTIFACTS-DESIGN.md` section 7): `release::release` runs a mixed release in the designed order against any `Forge`, `ImageRegistry` and `Registry`: stage artifacts (draft release, images pushed by digest, nothing public), publish the crates, promote the image tags, create the project tag through a caller-supplied step, then publish the draft release onto it. A step that does not finish stops the sequence: a held or unverified artifact means no crate is published and no tag exists, a failed file stage stops before any image is pushed, an image that cannot be tagged or a failing tag step leaves the release a draft. The artifact declarations are part of the plan identity (a changed declaration for the same commit is refused). `Select::{Both, CratesOnly, ArtifactsOnly}`; a dry run touches nothing. `Forge` gains `publish_draft`. Not reachable from the CLI yet (it needs a measured real forge, slice A3).

## 0.0.63

- Artifacts slice A4 (`docs/ARTIFACTS-DESIGN.md`, measurements in `docs/ARTIFACT-MEASUREMENTS.md`): `images::stage_images` pushes `image` artifacts BY DIGEST (no tag) through `crane`, after checking the local OCI layout's digest and platforms against the declaration; a tag already pointing at another digest holds the image before anything is pushed; the registry's served manifest is hashed and every child manifest is looked up before the image counts as visible. `images::promote_images` sets the tags last, checking all of them first and moving none if one is taken, reading each back. `ImageRegistry` trait with a fake and a `Crane` implementation; `classify_digest` tells absent from could-not-ask using the real crane wording. New ledger event `artifact_promoted`. Image sources are `dir:` OCI layout directories only: `oci-archive:` is refused with a named error (crane cannot push an OCI tar). Not reachable from the CLI yet (A6). Nothing about Docker Hub is measured.

## 0.0.62

- Artifacts slice A2 (`docs/ARTIFACTS-DESIGN.md`): `stage::stage_files` stages `file` artifacts into a DRAFT release through a `Forge` trait (tested against an in-memory fake; no real forge and no CLI path yet). Each file is hashed locally and must equal its declaration before anything is uploaded; an upload counts only when the bytes the forge serves back hash to the declaration; an existing asset is never replaced or removed (the same bytes with a ledger entry for this commit resume as already published, anything else, a partial asset or a public release is held); a forge that cannot be asked stops the run, resumable. Six `artifact_*` ledger event kinds.

## 0.0.61

- `[[artifact]]` in `releaseant.toml` (design: `docs/ARTIFACTS-DESIGN.md`, slice A1): installers (`kind = "file"`, a GitHub release asset) and container images (`kind = "image"`) are parsed and validated, every problem of every artifact listed at once; a field that does not belong to the kind, an unknown key, a path that leaves the artifacts directory, a bad hash, tag, platform or target are errors naming the artifact. `plan` prints one line per artifact after the crates. `artifact::combined_fingerprint` is the plan-hash extension: unchanged when there are no artifacts, so an old ledger still resumes. Nothing uploads yet and the run loop does not read artifacts (slice A2).

## 0.0.60

- Docs only: `docs/ARTIFACTS-DESIGN.md`, the design note for publishing installers (GitHub release assets) and container images against a declared SHA-256, read back by hash, never overwriting, tagging last; ROADMAP row R9. No code.

## 0.0.59

- Fix: an empty `--require-checks` entry (`--require-checks ""`, or `a,,b`) is refused at once with exit 2 and a message naming the entry, instead of being judged as a check with no name that can never be found and failing only after the whole `--ci-wait` (found in Fuel's second real publish). Docs: `docs/R5-LIVE.md` section 5 reads that publish (0.36.7, 61 min 34 s, loaded box) against the first: zero 429s again, the registry's share unchanged, the extra 910 s is local builds. Ledger and transcripts kept under `docs/rehearsal/`.

## 0.0.58

- `plan --check-rust-version` and `publish --check-rust-version` (off by default): a crate that declares a `rust-version` is refused (`RUST-VERSION`, exit 4, before the ledger opens or anything builds) when no live version of a dependency that satisfies the requirement fits it, judged from the `rust_version` the index records per version, or when a crate of the same set declares a newer one. The newest match being too new while an older one fits, and target-limited dependencies, are notes. Dev and optional dependencies are skipped. A registry that cannot be asked is an error, never a pass. New `Registry::version_infos`.

## 0.0.57

- `plan --check-names` and `publish --check-names` (off by default): for every crate whose planned version is not on the registry, the name is free (no versions in the index), or exists and has an owner of ours (`--owner LOGIN`, or `[names] owners` in `releaseant.toml`), or it is refused: a name held by none of ours is exit 4 (`NAME TAKEN`, with the owners), and so is a lookup that failed (`UNKNOWN`, never read as free). `publish` checks before the ledger is opened or anything is built. No owner named is an error. Read-only; crates.io's owners list is asked at most once a second.

## 0.0.56

- `--require-checks A,B`: `--require-green` judges only the named checks and fails closed (a named check that is absent or unfinished is exit 4, one that failed is exit 3, every other run is ignored). Without names it judges the checks that branch protection of `--protection-branch` (default `main`) requires, read from the forge; if that requires none or cannot be read, every run on the commit is judged as before, and a line printed first says which rule ran. Names are job names, not workflow names. Why: two queued self-hosted runs that gate nothing held Fuel's release up (`docs/R5-LIVE.md` section 4e).

## 0.0.55

- Docs: `docs/R5-LIVE.md` section 4 reads the real Fuel 0.36.4 publish (43 crates, one run, 46 min 24 s) from its ledger: no 429 at all (43 accepts in 29.5 min), builds are 89.8 % of the run, `fuel-datasets` dominates both build passes, and why `--require-green` was unusable there (two queued self-hosted runs outside the required checks), with the options. The ledger and transcripts are kept under `docs/rehearsal/`. No code change.

## 0.0.54

- Ledger: when an upload is rate-limited, the registry's own words (the 429 line cargo printed, cut to 400 characters) are kept as a `classified` event, `rate-limited: <line>`, so a ledger keeps the wording of each limit it met (the real baracuda run's 20 rate limits left only the parsed `retry_after`). New `Registry::take_rate_limit_text`, default none. Waiting and every outcome are unchanged.

## 0.0.53

- Docs: `docs/R5-LIVE.md` section 3 reads the real baracuda publish (73 crates, one run, 69 min 46 s) from its ledger: the time split, 20 real crates.io 429s (a burst of 46 accepted uploads, then about one a minute), the cost of each build pass (R8), and a 16 min 50 s stall that was the laptop sleeping. The ledger and transcript are kept under `docs/rehearsal/`. No code change.

## 0.0.52

- Docs: `docs/ADOPTION.md` gains "Notes for callers", the steps of a real multi-crate publish (`plan --check-externals` first, cross-repository order, the command with `--max-wait`, `--retries` and `--require-green`, rate limits, resume, `--reuse-verified-hours`, exit statuses, reading the ledger). No code change.

## 0.0.51

- New `publish` flag `--reuse-verified-hours N` (default 12; 0 = off). A crate the ledger shows as `verified` at the same commit and version no more than N hours ago is not built again, so a resume after a rate-limit stop, or each `--retries` run, no longer repeats the whole verification (105 minutes for Fuel's 43 crates at 0.35.2). The ledger records the crate as `verified` with `carried over, not built again: run <id> at <time>`, and the progress line says how many were carried over. The first run at a commit still builds everything. Additive.
- Measured (dry runs, no writes): `plan` and `verify` on baracuda `87957c57` (73 crates, 73 of 73 verified in 8.5 minutes) and fuel `3f6ec6a4` (43 crates; its `verify` failed at once because `baracuda-kernels-sys ^0.0.1-alpha.158` is yanked, and `plan --check-externals` says so in seconds); see `docs/R5-LIVE.md`.

## 0.0.50

- Measured live (`docs/R5-LIVE.md`): `--require-green` against the real forge exits 3 on a commit whose CI failed, 4 on a commit with no runs, and a green commit passes the guard. `--retries` against crates.io on the three rehearsal crates: confirmed after 1 run (0.0.2, no lag seen), and after 2 runs when the first `cargo publish` was made to fail (0.0.3, failure injected at the cargo boundary; a real transient failure and a lagging index remain unmeasured). First real `phase` ledger events recorded.
- Fix: with `--retries`, a run that stopped is reported as `the run did not complete: <reason>` (it said `not yet on the registry` and showed the line ending as `\r\n`).
- Docs: `docs/ADOPTION.md` maps `publish-loop.sh` and `publish-when-green.sh` to the flags; `docs/REHEARSAL.md` corrected (the vault has no crates.io token entry).

## 0.0.49

- New `publish` flags, both off by default (ROADMAP R5, retiring the hand-written publish loops). `--retries N` (with `--execute`; `--retry-pause` seconds) runs again after any failure until the index, asked afresh, lists every crate of the plan at its version and not yanked; a held version or a checksum mismatch stops it at once. `--require-green` (`--github OWNER/NAME`, `--ci-wait` seconds) waits for the commit's CI runs and refuses unless all succeeded: exit status 3 on a failed run, 4 on no answer (no runs at all is not green). Additive: without them nothing changes. New `ci` and `retry` modules; `tests/ci_cli.rs`.

## 0.0.48

- Fix: a run id (and so its scratch directory) is unique within a process. It was the first 8 characters of the SHA, the second and the process id, so two runs on one commit in one second inside one process (the in-process tests, or a binary wrapping `releaseant::cli::run`) shared a scratch directory and the first to finish deleted the other's archive. A per-process counter is now part of it. The run id in the ledger gains a fourth field.

## 0.0.47

- New public API: `releaseant::cli::run(args)` (and `run_code`, the same returning the exit status as a number) is the whole command line; `src/main.rs` is a one-line call to it, so the library's CLI can be tested in process and wrapped by other binaries. Additive: behaviour, output and exit statuses are unchanged (clap errors, help and version included). New `tests/cli_inproc.rs`.

## 0.0.46

- Ledger: new event kind `phase` with timing notes, so a run says where its wall time went: package time, `cargo check` time per crate, and for each upload the offsets of cargo publish's status lines (first `Compiling`, `Verifying`, `Finished`, `Uploading`, `Uploaded`, `Waiting`, `Published`). Ledger-only: progress output is unchanged, and no check is skipped or reordered. Not yet seen on a real upload.

## 0.0.45

- Docs only: the README Status line says the crate is published (0.0.44) and early, pre-1.0, instead of "not ready for developer use"; the Install section no longer says "once it is published". ROADMAP R7 is closed with the evidence in `docs/PUBLISH-PLAN.md`.

## 0.0.44

- Docs only: `docs/PATENT-SWEEP.md` ninth pass reads the four patents the earlier passes had seen and not read (hits 63 to 66, every independent claim): all outside as read, none needs review. The sweep stays INCOMPLETE; not legal advice.

## 0.0.43

- CI only: the portfolio workflow is pinned to coderipper `b45eb41` (0.10.0, with the default-branch exclusion) instead of `c665210` (0.8.19), which turned the portfolio job red on `main`.

## 0.0.42

- README: the hello-world is the first section (SHA, `plan`, dry-run `publish`), run by `tests/readme.rs` on every CI OS and now a named CI step; the metadata paragraph moved below it; wording fixed after three fresh-eyes trials of the packaged form (demo directories, any README text, git identity, "the release owner" for "the PM").
- Package: an `include` list (the package no longer ships `HANDOFF.md`, `CLAUDE.md`, `.github/`, `docs/` or the ROADMAP); CI job `package` runs `cargo package --locked`.

## 0.0.41

- Docs only: the owed patent re-sweep is done (eighth pass in `docs/PATENT-SWEEP.md`: 12 queries, 16 new patents read at every independent claim and 3 re-read, all outside as read; the plan's Q14 control was not met as written, recorded), ROADMAP R6 updated, and `docs/PUBLISH-PLAN.md` (the plan to publish releaseant itself; not run).

## 0.0.40

- Docs only: `docs/PATENT-RESWEEP-PLAN.md` (the exact queries, reads, wording rule, estimated cost and recording place for the owed re-sweep; nothing in it has been run) and `docs/HAND-PUBLISH.md` (checklist for a crate published by hand and the ledger line that clears the Held stop).

## 0.0.39

- Docs only: ROADMAP R6 marks the two second-hand rows (commit is origin's tip, 0.0.33; refuse a version the registry holds without our upload, 0.0.35) as done.

## 0.0.38

- Docs only: `docs/ADOPTION.md` section 3 no longer tells baracuda to `--exclude baracuda-cuda-seam`; it is in the set (PM, 2026-10-31), with the check at `ed1699af`.

## 0.0.37

- Docs only: R5 item 6 in `docs/R5-ADOPTION-DRYRUN.md`: baracuda `ed1699af` plans 73 crates with `baracuda-cuda-seam` in the set (line 58, after `baracuda-cuda-emit`), the exclusion dropped by the PM's decision; an earlier reading at `8f9b3013` is replaced.

## 0.0.36

- Docs only: R5 update in `docs/R5-ADOPTION-DRYRUN.md`: fuel `59bcbd3d` and baracuda `8f9b3013` dry runs; the hand-published seam trio is `Held`, the PM ledger line that clears it, and the run clearing it on a copy of the ledger. Registry checksums equal a `cargo package` of that commit on one machine; cross-machine reproducibility is not measured.

## 0.0.35

- Behaviour change: a crate already on the registry that this tool did not upload now stops the run (`Held`), dry runs included (DESIGN section 17). Only an `UploadStarted` or `Visible` ledger event for that crate, version and commit lets a run treat it as already published. No override flag; the content comparison is not built.

## 0.0.34

- Docs only: the design for a version the registry already holds (DESIGN section 17): no code. A held version with no ledger entry for this SHA becomes a report line and a resumable stop, no `--accept-held` override until asked; content comparison options, with same-machine packaging reproducibility measured and cross-machine not.

## 0.0.33

- `publish --execute` refuses a commit that is not the tip of origin's default branch (asked of origin with `git ls-remote --symref`; an unreadable origin is a refusal too). `--allow-not-tip` overrides; dry runs are not checked (DESIGN section 16).

## 0.0.32

- Docs only: the patent re-sweep for the partial-publish and per-crate-tag family (seventh pass, `docs/PATENT-SWEEP.md`): three queries, three claim-1 reads, nothing found, low confidence. The sweep stays INCOMPLETE ("outside as read"). The owed re-sweep is NOT done (ROADMAP row kept).

## 0.0.31

- `publish --only NAME --tag` tags each selected crate that is on the registry as an annotated `<crate>-v<version>` on the run's commit, pushed and read back; there is no project tag for a partial run, and a selected crate that did not land is named and left untagged while the others are tagged (PM ruling, DESIGN section 15). `--tag-version` cannot be combined with `--only`. `releaseant tag --crate NAME` tags one crate on its own. The whole-project `v<version>` is unchanged and still comes only from a run that publishes the entire plan. Ledger: one `tagged` event per tag, with the crate and the tag name. Library: `TagRequest::tag`, `tag::{release_tag, crate_tag, landed_crates}`.
- A crate that was already on the registry is tagged only when the ledger shows this commit uploading it (a resume of the same run); one published earlier from another commit is reported as `published earlier, commit unknown` and left untagged, because a tag on this commit would point at source the registry never saw. A crate tag that exists on another commit is refused, never moved.
- Not done: the patent re-sweep for this capability family (ROADMAP, owed before any release).

## 0.0.30

- `docs/DESIGN.md` section 15: design for tagging a partial publish (R6 row 3): per-crate `<crate>-v<version>` tags for `--only --tag`, full runs unchanged. Records the PM's ruling (per-crate tags for a partial publish; `v<version>` only when the whole plan is published) and that a patent re-sweep is owed, now a ROADMAP row. Design only.

## 0.0.29

- `publish --only NAME` (repeatable) runs just the named crates: every other crate of the plan is left out through the `--exclude` path (not packaged or verified, recorded in the ledger as `excluded from this run: not selected by --only`), and a named crate that needs a left-out crate needs it on the registry already. Not combinable with `--exclude` (clap, and `PipelineError::OnlyWithExclusions` for library callers); an unknown name is an error; a partial run is not tagged. `plan --only` shows the same selection.
- `plan --registry` prints `(on registry)`, `(not on registry)` or `(registry unknown: why)` after each crate; a failed lookup is never "not on registry". The default `plan` output is unchanged (R6 row 2, DESIGN section 14). Seen on this repo: `releaseant 0.0.28 (not on registry)`; the "on registry" state is covered by the unit test of the wording and the existing index-lookup tests, not by a live crate of this repo.

## 0.0.28

- `docs/DESIGN.md` section 14: design for `--only` (partial publish) and `plan --registry` (R6 row 2, from the Vulkane publish). Design only; no code change yet.

## 0.0.27

- `publish` prints one progress line per step on stderr with the time since the command started (`[03:12] uploading foo 0.1.0`, `upload returned foo 0.1.0 (17 s)`, `read back, visible`, waits, skips), so a long run is no longer silent (R6 row 1, DESIGN section 13). The lines mirror the ledger (the ledger gains an observer called after each append); packaging and each verification get their own lines. stdout, exit codes and the ledger are unchanged. Library: `progress` module, `PublishArgs::on_progress`, `verify::verify_set_with`.

## 0.0.26

- `docs/DESIGN.md` section 13: design for per-step progress lines on stderr during `publish` (R6 row 1, the PM's silent 20-minute run). Design only; no code change yet.

## 0.0.25

- `docs/PATENT-SWEEP.md`: sixth pass, the WIPO Patentscope pass (route B) through the web search tool limited to `patentscope.wipo.int`, nine dated queries (P1 to P9), one per idea. Five returned no patent record, four returned unrelated records; one record read with `tools/patent-claims.py`, outside as read. Recorded as low-confidence "found nothing"; the sweep stays INCOMPLETE; what was not searched or read is listed.
- `docs/FIRST-REAL-USE.md`: "Notes from the PM's two real publishes" (unpopped 0.34.11, configurant 0.5.33): three first-hand candidates from the PM (silent run, no `--only`, tagging a partial publish) plus two second-hand, labelled so.

## 0.0.22

- `docs/FIRST-REAL-USE.md`: the first real run (configurant `64e090a`, 0.5.22, five crates, `releaseant 0.0.21`, run by the PM, exit 0) is recorded as *observed*: 404 s in all, per-crate upload times, the 23-event ledger in order, `published and read back` five times and the tag read back from origin. Verified afterwards against crates.io (all five at 0.5.22) and the origin tag. Failure and recovery paths are still unseen and are marked so.

## 0.0.21

- `docs/FIRST-REAL-USE.md` re-done after a second dry run at configurant `daa0fd1` (0.5.21, 0.0.19 built from releaseant `origin/main`; exit 0, empty stderr, 217 s): a new section 0 says how to get a binary (none is installed) and how the version flows from the commit's manifests to the tag; `readback` exits 1 when crates are absent (expected before a first publish); the ledger order is five `verified`, then `planned`, then `finished` (the runbook had `planned` first, wrong since 0.0.6).

## 0.0.20

- `docs/PATENT-SWEEP.md` fifth pass: the last eleven results seen but unread read claim by claim (hits 33 to 43), all outside as read; 43 read in all, none needs review, no result a query returned is unread. Claims for these came through a summarising fetch (paraphrase), recorded under Limitations. The sweep stays INCOMPLETE; the PM accepted the 43 reads as sufficient for the first publish (2026-10-30), listed the routes not run with costs in the sweep, and scheduled WIPO Patentscope as a ROADMAP row.

## 0.0.19

- `publish` prints the metadata warnings as soon as they are known, before the first build or upload, instead of after the run: a run that fails or is interrupted later (a missing external, a cargo refusal) used to lose them, and a long run showed them last. `PublishArgs::on_warnings` is the hook (`None` keeps the old behaviour of reading `Summary::warnings`); `plan` and `verify` already printed them up front. Test `warnings_are_shown_before_anything_is_built`; control: moving the call to the end of `publish` makes it fail (the scratch `target` directory exists by then).

## 0.0.18

- A project setting for the required metadata fields (ROADMAP R6): `releaseant.toml` at the root of the repository, read from the commit being published, never the working tree, so the requirement is versioned with the release it governs: `[metadata]` with `require = ["keywords", "rust-version", "readme"]` makes those warnings errors on every `plan`, `verify` and `publish` of that commit. The command line's `--require-metadata` adds to it; neither relaxes the other, and neither relaxes what is an error anyway. An unknown key, a wrong type, bad TOML or an unknown field name is an error naming `releaseant.toml` and stopping before anything is written (a misspelt requirement that enforced nothing would be worse than none). New module `config`, `Prepared::config`, `PipelineError::Config`; new dependency `toml` 1.1.8 (newest on crates.io). The error text for a required field now says `required by --require-metadata or releaseant.toml`.

## 0.0.17

- `docs/FIRST-REAL-USE.md`: the runbook for the first real publish (the next ConfigurAnt batch, 5 crates, run by the PM with the lane on call): preconditions with the expected output of each, the exact commands, what each output line means, what to read back afterwards, and the recovery for every failure including `PUBLISHED but not tagged`. Built from a full dry run of the same set (753 s on a loaded machine, ledger of 7 events, shared checkout untouched). Writing it found that against the real registry any cargo refusal the tool has no sample for (a missing token, name taken, validation) prints `INTERRUPTED: unrecognised upload result for X: ...` and stops the run, not `FAILED:`.
- `docs/PATENT-SWEEP.md` fourth pass: six more of the unread results read claim by claim (hits 27 to 32), all outside as read; 32 read in all, 11 unread and listed. The closest on its face is the BlueTie application's claim 1 (identify dependencies, determine ordered lists of execution); its grant (lapsed) and abandoned continuation need a web browser downloading modules from a server and hard versus soft dependency types. One design constraint added.
- `SECURITY.md`: a "Supported versions" section, the PM's text verbatim (the latest line gets security fixes; an older line a backport only when it is small; no support period is promised).

## 0.0.16

- Pre-upload metadata check (ROADMAP R6), split by who refuses (PM, 2026-10-29). **Errors** stop `plan`, `verify` and `publish` before anything is written: no `description`, neither `license` nor `license-file`, more than five `keywords` or one crates.io refuses (ASCII, at most 20 characters, starting alphanumeric, only letters, digits, `_`, `-`, `+`), more than five `categories` or one that is not a crates.io slug, a named readme or licence file that is missing. **Warnings**, listed on stderr with exit 0: no `repository`, README, `keywords`, `categories` or `rust-version`. `--require-metadata FIELD,...` (on `plan`, `verify` and `publish`) turns chosen warnings into errors. Every problem of every planned crate is listed with what to add; crates outside the plan (excluded, `publish = false`) are not looked at. New modules `preflight` and `categories` (crates.io's 104 category slugs as of 2026-10-29), `PipelineError::Metadata`, `pipeline::check_metadata`, `PublishArgs::require_metadata`, `Summary::warnings`, more fields on `metadata::Package`. Found by mutating the README sample: deleting `description` used to leave `plan` and the dry-run `publish` green (cargo package only warns). At `origin/main` on 2026-10-29 every real set plans with zero errors and only warnings; see `docs/ADOPTION.md` open item 1.
- The README sample is now a complete workspace (workspace-inherited metadata); README tests delete its `description` and expect `plan` to fail naming the crate, delete its README files and expect warnings, and exercise `--require-metadata`.
- The run id, which names the scratch directory, now includes the process id: two runs on the same commit in the same second shared one scratch directory and the first to finish deleted the other's archive (found by parallel tests on identical demo commits).

## 0.0.15

- `docs/PATENT-SWEEP.md` third pass: five of the seen-but-unread results read claim by claim (hits 22 to 26, starting with a log-based transaction manager, read through its grant), all outside as read. 26 read in all, none needs review; 17 results remain unread and are listed. One design constraint added.
- `docs/ADOPTION.md`: the R5 adoption note with dry-run evidence for Unpopped (4 crates) and PersistAnt (9) at their tagged releases and at current `main`, compared with the order `workspace-publish.py` actually published in (from crates.io's `created_at`) and with a real-registry `readback` of all 13 crates; adoption order and a first-real-use sequence; six open items, the first found by this work (a missing `description` or `license` is not caught before upload).
- README: a sample workspace (the three manifests), the install time, and what to do with `.releaseant/`, after a second fresh-eyes trial. `tests/readme.rs` now builds the demo workspace from the README's own `toml` blocks, so the sample is the sample that runs (checked by mutation: a wrong dependency version in the README fails the test).

## 0.0.14

- Tag after publish (CIRESNAVE-EXPECTATIONS 6.20; replaces `tools/tag-release.sh`): `releaseant tag --sha S --version V [--name N] [--execute]` and `publish --execute --tag [--tag-version V] [--tag-name N]`. An annotated `v<version>` on exactly the published commit, pushed alone to origin and read back; the commit must be on an origin branch; an existing tag is never moved, whether local, on origin, annotated or lightweight (the script's `^{}` lookup missed a lightweight one); dry-run unless `--execute`. `--tag` tags only when the run has put everything on the registry and nothing was excluded, picks the one shared version or asks for `--tag-version`, and records an `EventKind::Tagged` ledger event. New module `tag`, `Summary::plan`.

## 0.0.13

- `docs/PATENT-SWEEP.md` second pass (the PM's condition for the first crates.io publish): one `patents.google.com` query each for ideas 6 to 9 with a positive control, and eight more patents read claim by claim (including the three priority reads from the first pass). 21 read in all, none needs review. A fourth published application, Red Hat's "Tagging non-upstream source code", was checked for a grant and the grant was read; two design constraints added.

## 0.0.12

- `docs/PATENT-SWEEP.md`: first-pass patent sweep of the code at 0.0.11 (13 patents read claim by claim, none needs review; routes not run and ideas with thin coverage are listed in the file). It is not complete until the PM accepts those gaps. The README no longer repeats the version number.

## 0.0.11

- README rewritten around a ten-line hello-world (`plan`, dry-run `publish`, the not-a-SHA error). `tests/readme.rs` runs every `$ ` command in the README's console blocks against a demo workspace and compares the output with what the README prints, so the README cannot drift (checked by mutating one README line: the test fails).
- `publish` prints the ledger path with forward slashes on every platform (it printed `.\.releaseant/ledger.jsonl` on Windows). Found by the fresh-eyes trial; `tests/readme.rs` compares the output exactly.
- A branch name or short SHA for `--sha` is refused with `get one with `git rev-parse <it>``.

## 0.0.10

- `--repo` naming a directory that is missing or is not a git repository is reported as such, with git's own message (`SourceError::NotARepository`). It used to be reported as "not a commit in this repository", the same text as a SHA that really is unknown, which hid a mistyped path.

## 0.0.9

- `publish --exclude NAME --exclude-reason TEXT` leaves a crate out of the run (nothing packaged, verified or uploaded for it) and records `excluded from this run: <reason>` in the ledger; `plan --exclude NAME` previews it. A planned crate that needs an excluded one still needs it on the registry (`missing_externals` now treats a publishable member outside the plan as external). `Plan::without`, `PublishArgs::excluded`, `PipelineError::{ExclusionWithoutReason, ExclusionForUnknownCrate}`. Found by `plan` on baracuda: `baracuda-cuda-seam` could not be left out.

## 0.0.8

- External prerequisites: `externals::missing_externals`, `Registry::versions`, `Index::versions`; `publish` refuses (before writing anything) when a dependency outside the set is not satisfiable on the registry; `plan --check-externals`.

## 0.0.7

- R4 preparation: `docs/REHEARSAL.md` and `docs/rehearsal/rehearse.sh` (the real-registry rehearsal on three placeholder crates, run by the PM with the token; the lane never sees it). Names verified free.

## 0.0.6

- R3b: `releaseant` CLI (`plan`, `verify`, `publish` (alias `resume`), `readback`, `yank`; dry-run unless `--execute`), real crates.io registry (sparse-index lookups, `cargo publish` adapter with SHA-256 of the uploaded `.crate`, server-advised rate-limit waits), `pipeline` (archive, package as a set, verify, run, consumer checks for recorded verification exceptions), `yank` with recorded reasons. `Cargo::package_set`. New `EventKind::Yanked`.

## 0.0.5

- R3a process layer: `source` (commit archive, independent of line-ending config), `cargo` (run cargo, package), `classify` (cargo output against captured samples; unknown stays unknown), `verify` (build the extracted tarballs). Captured cargo output in `tests/fixtures/`. Real-cargo test of the dev/optional dependency table.

## 0.0.4

- R2 core library: metadata parsing, publish plan (edge rule, cycle error, prerelease check, deterministic order), append-only ledger, run loop with resume, rate-limit waits, read-back and checksum comparison, over `Registry`/`Clock` traits with a scriptable fake. Decisions on the DESIGN review items recorded in `docs/DESIGN.md` section 10.

## 0.0.3

- R1 design: `docs/DESIGN.md` (publish-set rule measured with real `cargo package`, cycle = error, failure classification, ledger and resume, read-back, yank policy, test plan with a negative control per trap).

## 0.0.2

- R0 survey: `docs/SURVEY.md` lists what the hand-written publish tooling does, what it shares, and what none of it does.
- LICENSE-MIT holder is now "The releaseant contributors" (PM, quoting CireSnave 2026-10-24 on decision 263: "Go with your recommendations").

## 0.0.1

- Repository seeded by the PM: CI, deny policy, licences, roadmap and first handoff. No code yet.
