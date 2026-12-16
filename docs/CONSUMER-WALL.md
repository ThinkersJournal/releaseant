# Consumer wall: what fuel and baracuda still need to drop their hand-written publish loops

Status: **plan only; nothing built, run or edited in any other repository.** Read 2026-12-16 at releaseant `origin/main`
`2534691`, fuel `origin/main` `fa883ac`, baracuda `origin/main` `644bff4`, and the PM's `tools/` directory (outside any
repository; read as files, not at a ref). "Not read" is stated where it applies.

## What the loops do today, and who covers it

| Loop behaviour (source) | releaseant flag or step | Covered? |
|---|---|---|
| Refuse unless every required status context is green on the commit (`tools/publish_repo.py` docstring) | `--require-green`, `--require-checks`, `--protection-branch`, `--ci-wait` | yes, by name; the match to each repository's real required contexts was not read |
| Publish only crates newer than crates.io; dependency order | `plan`, the registry-state read, `publish` | yes |
| Retry 429s until the "try again after" time (`workspace-publish.py`, `publish_repo.py`) | waited out inside a run | yes (ADOPTION note 4; measured 2026-11-02) |
| Retry on any failure until the registry shows every crate (`tools/publish-loop.sh`) | `--retries`, `--retry-pause`, `resume` | yes for a failed run; the loop's retry on "not tip" after a merge moves main is `--allow-not-tip` or a new `--sha`, a choice the caller makes |
| Read every crate back from the registry | read-back in `publish`, `readback` | yes |
| Tag `v<version>` only after read-back (`tools/tag-release.sh`) | `--tag`, `--tag-version`, `--tag-name` | yes |
| A hold check before publishing (`publish_repo.py`: "the PM reads it first") | none | **no**: stays the PM's, by design |
| Clean archive of the commit under `C:/pubwork` | `publish` works from `git archive` of `--sha` | yes |

## fuel

- No publish script lives in the repository; the loop is the PM's tooling. `scripts/release-preflight.sh` runs fuel's own
  dev-dependency-cycle check "before `releaseant publish`" and nothing more.
- To drop the PM's loop for fuel: (1) the PM calls `releaseant publish --execute --tag` directly (the one command in
  `docs/ADOPTION.md`); (2) on Windows with `sccache`, `RUSTC_WRAPPER` must be unset (os error 206, ROADMAP C10; the
  message now names it); (3) `verify` of the whole set took 2 to 3 hours on the loaded box (ADOPTION), so the first full
  run needs a window, and `--only` (C11) re-verifies one crate after a failure.
- Not read: whether a `--execute` run of fuel has been made with these flags since 2026-12-07 (that is the PM's ledger).

## baracuda

- Its `scripts/publish.ps1` is already deleted; `scripts/preflight.ps1` keeps the licence check and the
  emit/parse `MAJOR.MINOR` rule and runs before `releaseant publish`.
- To finish: the release job (or the PM) must pass `--tag-version` naming the stream, because the set has two version
  streams (`0.116.0` and `0.1.0-alpha.279` at 2026-12-15, `docs/R5-ADOPTION-DRYRUN.md`); a guess is refused by design.
- 67 of its 73 crates warn `rust-version` missing; harmless unless `--require-metadata rust-version` is set.

## What releaseant could still change

Nothing found that blocks either consumer. The two open gaps are not code: the PM's hold check (stays with the PM) and an
`--execute` run that has not been measured here for fuel at the current ref.
