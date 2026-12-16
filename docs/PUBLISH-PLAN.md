# Publish plan for releaseant itself (not run by this lane)

**Update 2026-10-31: the PM published 0.0.44 and tagged `v0.0.44` (`d3f9e0e6`); see "Outcome" at the end. The text below is the plan as written before that, kept as history.**

Prepared 2026-10-31 for the PM. **Nothing in this file has been executed**: no `--execute`, no upload, no tag. crates.io
holds only the `0.0.0` placeholder of `releaseant` (index read 2026-10-31: one line, `vers 0.0.0`, not yanked, published
2026-10-22). Unpublished since then: 0.0.1 to the current version in `Cargo.toml`.

## What is ready (each read at a named ref)
- The owed patent re-sweep is done; its record is private (board 635 A), not in this repository.
- Dry run of the tool on its own repository at `eed29cd988c6b8ff28e297b0ad181c3035cfab18` (0.0.40), release build of the
  same commit, `--ledger` in a scratch file: `plan --registry --check-externals` printed `releaseant 0.0.40 (not on
  registry)` and "every dependency outside the set is on the registry"; `publish --tag` (dry run) packaged 1 crate, verified
  it (the extracted `.crate` built), printed `releaseant: would upload` and `would tag v0.0.40 -> eed29cd9...`; exit 0.
- Metadata at that ref: `license = "MIT OR Apache-2.0"`, `repository`, `readme`, `keywords`, `categories`, `rust-version =
  1.88`; both licence files and the README are in the tree.

## What to publish
One crate, at the merge commit of the PR that carries this file (its version is the PM's to allocate; the PR's version is
the one that goes up). Publishing the commit just before it, `eed29cd9` (0.0.40), would also work but leaves this file and
the sweep record out of the published crate.

## Steps (the PM, after "release")
1. `git fetch`, then take the full SHA of `origin/main` once the PR is merged: `SHA=$(git ls-remote origin refs/heads/main | cut -f1)`.
   A real upload refuses a commit that is not origin's tip, so publish right after the merge, before main moves.
2. Dry run first, from a build of the same commit (`cargo build --release`): `releaseant publish --sha $SHA --tag` (no
   `--execute`). Expect `releaseant: would upload`, `would tag v<version>`, exit 0, no `HELD` (an unpublished version).
3. `cargo login` or `CARGO_REGISTRY_TOKEN` for the account that owns the `releaseant` placeholder; ReleaseAnt never reads
   the token.
4. `releaseant publish --sha $SHA --execute --tag`. One crate: no ordering, no rate-limit wait expected (a first version of an
   existing name is not a new-crate burst). It reads the index back and compares the checksum, then creates and pushes the
   annotated `v<version>` and reads it back.
5. Afterwards: `releaseant readback --sha $SHA` shows `present (<sha256>)`; `git ls-remote --tags origin v<version>` shows the
   tag on `$SHA`. Say where it was read.
6. If cargo is interrupted: re-run the identical command (it asks the registry first). If the output says `HELD`, someone
   published this version outside the tool: follow `docs/HAND-PUBLISH.md` steps 7 to 9 (the PM adds the ledger line).

## Not known, said plainly
- The first real publish of ReleaseAnt by ReleaseAnt has not happened; the dry run above is the nearest evidence.
- The `0.0.0` placeholder's owner and the token's rights were not checked (a token cannot be read here).
- Windows only: every run of the tool so far was on this machine.
- (The crate page text was checked by the ease gate below.)

## Ease gate (EXPECTATIONS 6.24, CireSnave 2026-10-28), done 2026-10-31 on branch `ease-gate`

PM `[TASK]` of 2026-10-31: ReleaseAnt is developer-facing, so ease is a release gate. Version at gate. Read at the PR head
named in the `[READY]`; the numbers below are of the package built from that tree.

| gate item | result |
|---|---|
| README opens with a hello-world a stranger can copy | **done.** `## Hello` is now the first section: the SHA line and two commands (`plan`, then a dry-run `publish`) with their real output, then the demo workspace they ran on. The earlier README opened with the install and a long metadata paragraph before the commands; the paragraph moved to "Before it uploads anything: the metadata check". Honest size: three commands to type, about fifteen lines with the output, not ten |
| The example is compiled and **run** in CI on Windows and Linux | **done.** `tests/readme.rs` builds the demo workspace from the README's own `toml` blocks, commits it, and runs every `$ ` line with the real binary against the output the README prints. It already ran in the `test` matrix (ubuntu, windows, macos). It now also has a named CI step, `README hello-world (compiled and run)`, so a red README is visible as such. **Seen green on GitHub** at head `a7f06b4` (run 41217810693): in the named step `running 1 test ... ok` on ubuntu-latest, windows-latest and macos-latest, and the same test inside the full `cargo test` of each leg |
| What the package contains is right | **done.** `Cargo.toml` had no `include`, so the package shipped `HANDOFF.md`, `CLAUDE.md`, `.github/`, `docs/` and the ROADMAP; it now ships `src/`, `tests/`, `README.md`, `CHANGELOG.md`, `SECURITY.md` and both licences, 9 files plus source and tests |
| The package builds from its tarball, kept by CI | **done.** `cargo package --locked` verifies the tarball builds (Windows locally: ok), and the new CI job `package (ubuntu-latest)` runs it: success at head `a7f06b4`. All 15 checks of that run were green (fmt, clippy, doc, deny, package, test x3, CodeQL, portfolio) |
| Fresh-eyes trial of the **packaged** form, 3 of 3, **on the final text** | **3 of 3 PASS on the README as shipped (0.0.42, README identical to the one in the head named in the `[READY]`), by the trial agents' own reports** (fresh Sonnet subagents, one at a time, each given only the unpacked `.crate` and its `README.md`, told not to read `src/` or `tests/`; each ran `cargo install --path .` from the unpacked package, built the demo workspace from the README, and ran the README's commands). Three earlier runs on draft READMEs are listed below as history, not as the gate |
| Placeholder's owner | `cargo owner --list releaseant` (read 2026-10-31) printed one name: `ciresnave (CireSnave)`. A user owner, no team. **The token's right to publish is UNTESTED.** That command lists owners; it does not show whether the token a publisher will use may publish, and no token was read or tried here. The first `--execute` is the first proof. |

### The trials (each in a fresh directory with its own install root and target dir)

**On the final text (the gate).** Package `releaseant-0.0.42.crate`, sha256 `a7e1bc5d5fc9cca957c159533751b63593e5857cae4e21ad2ad4afdfa09d4da6`, built from commit `662f5c5` with `cargo package --locked`.

| run | result | install | what the agent said (condensed) |
|---|---|---|---|
| F1 | PASS: output matched line for line, `plan --sha main` refused, exit 0, 0, 2 | 3m44s | nothing blocked; the README does not say how to make the empty files (it used `: >` and `echo`); the Hello section does not mention the network (it does, further down); the status banner above a working Hello is "mildly confusing" |
| F2 | PASS, output matched | 1m12s | nothing blocked; could not test the `~/.cargo/bin` claim (it overrode the install root); the README does not say what the network is needed for in Hello; Windows `LF will be replaced by CRLF` git warnings may make a reader hesitate |
| F3 | PASS, output matched | 1m39s | nothing blocked; "Rust 1.88 or newer" appears only under the crates.io install heading; the CRLF warnings are not mentioned |

Not fixed on purpose, so that the text the trials passed is the text that ships: a line saying the dry run needs the network in the Hello section, how to create the empty files, the Windows CRLF note, and the banner. Each is a minor remark by an agent that reached the result; changing the README would mean running the three again.
Git identity was configured on the box in F1 and F2 (F3 set one itself), so the README's "if git asks" line is not tested by the final runs.

**Earlier drafts (history, not the gate).** Three runs on READMEs a few lines different from the final one, all PASS; they produced the fixes now in the README: the `mkdir -p` line, "any text" for each crate's `README.md`, the git-identity note, `cd` into "the unpacked package's directory", and "the release owner" for "the PM" (trial 3 of those called "the PM" jargon).

The trials were on Windows. Not run: a Linux or macOS stranger trial (CI builds and tests the README example on both), a machine without a git identity, and `cargo install releaseant` (impossible until published). The status line "not ready for developer use" is kept until the first release; flipping it is part of the publish. Transcripts are the agents' reports, not stored here.

## Outcome (2026-10-31, after the PM's publish of 0.0.44)

The PM ran the publish; this lane did not. Per the PM: 0.0.44 is visible on crates.io (read back), the `0.0.0` placeholder is no
longer the newest, and tag `v0.0.44` reads back from origin as `d3f9e0e68eec1991bb30c0556f0e6127bd3c6be9`. I checked the tag
locally: `git rev-parse 'v0.0.44^{commit}'` printed that SHA, and `gh pr view 43` says #43 merged as the same commit.
**The token's right to publish, UNTESTED above, is answered:** the PM's publish right worked on this crate. (The lane never
read a token; this is the PM's report.)

**Fourth fresh-eyes trial, of the form a stranger uses (`cargo install` from crates.io).** One Sonnet subagent, told nothing
but the crate name, working in a fresh directory, own install root and target dir, and reading only the README the registry
cache holds for 0.0.44. By its own report: `cargo install releaseant --version 0.0.44 --locked` succeeded (89 s); the demo
workspace built from the README; `plan`, the dry-run `publish` and `plan --sha main` matched the README's output (only the
timestamps differ) with exit codes 0, 0, 2; nothing blocked. It noted the README's stale Status and "once it is published"
Install text, which 0.0.45 fixes. A git identity was already set on the box ("if git asks" not exercised); the CRLF warnings on
Windows are git's. Windows only. Not run: a Linux or macOS stranger and a machine with no git identity. The agent's report is not
stored here.

## Fifth fresh-eyes trial, 2026-11-20 (no git identity)

A Sonnet subagent ran `cargo install releaseant --version 0.0.50 --locked` (exit 0, 59 s on 2 jobs) and followed the shipped
README with HOME, GIT_CONFIG_GLOBAL and GIT_CONFIG_SYSTEM pointed at nothing and no GIT_AUTHOR_* set. `git commit` failed
exit 128 "Author identity unknown" (the README only said "if git asks who you are"); after a local `git config` the `plan`,
`plan --sha main` (exit 2) and dry-run `publish` outputs matched the README, exits 0, 2, 0. Windows only, one agent, not a
human; the agent's report is not stored here. Friction found and what was done: the identity step had no commands (README now
names them); the build-time estimate was pessimistic (59 s; README now says one to a few minutes); the demo workspace is
assembled by hand (fixed 2026-11-21: `examples/make-demo.sh` builds it and ships in the package, ROADMAP R7); git's "master" hint on
`git init` is git's own noise (left). Not tried at the time: a Linux or macOS stranger (Linux was done 2026-12-04, below; macOS is still not tried).

## Linux fresh-eyes trial, 2026-12-04 (ROADMAP C9)

A Sonnet subagent, in a clean `rust:latest` Docker container on WSL2 (not bare-metal Linux; nothing mounted, no
tokens), ran `cargo install releaseant --locked` from crates.io (0.1.0, exit 0, about 3 minutes on 2 jobs) and followed
the shipped README: `plan` and the dry-run `publish` matched (timestamps aside), `plan --sha main` gave the README's
error, and `examples/make-demo.sh` worked. One agent, not a human; its report is not stored here. Friction: the demo
script pointed at a file the demo does not have, the README did not say to start in an empty directory, and it did not
name OpenSSL headers and `pkg-config` (the Linux build compiles `openssl-sys`; a system without them was not tried).
Those three are fixed. Left: the packaged README has CRLF line endings. Still not tried: macOS, a human.

## Sixth fresh-eyes trial, 2026-12-16 (ROADMAP R7)

A Sonnet subagent, on Windows, with HOME, GIT_CONFIG_GLOBAL, GIT_CONFIG_SYSTEM and CARGO_HOME pointed at empty places and no
registry token, ran `cargo install releaseant --locked` from crates.io (0.1.5, the newest published then; exit 0, 124 s on 2
jobs) and followed the shipped README, building the demo workspace by hand. The identity failure (exit 128) and its fix, `plan`,
the dry-run `publish` and the `plan --sha main` error all matched, exits 0, 0, 2 (the README did not give the 2; it does now).
Not run: `examples/make-demo.sh`, `cite-update`, `--check-names`, any `--execute`. One agent, not a human; its report is not
stored here. Friction: the README's build time (59 s) was half the 124 s measured (now names both); the `verified core` line
came after `verifying app` where the README sample shows it before (the order of those lines is timing; left); git's "master"
hint (git's own noise, left); `releaseant` must be on PATH, which a custom CARGO_HOME does not do (a normal rustup setup does;
left). The README's claim of "four" recorded trials is behind the count (not changed here: the count is for the PM to confirm).

## Index of the ten fresh-eyes runs (the README's count; each is an AI agent, none a human, no report stored)

| # | What | OS | Where above |
|---|---|---|---|
| 1-3 | Three runs on draft READMEs, all pass; the fixes they caused are in the README | Windows | "Earlier drafts" |
| 4-6 | Three runs on the final 0.0.42 text from the unpacked package, 3 of 3 pass | Windows | the packaged-form row and "The trials" |
| 7 | `cargo install` of 0.0.44 from crates.io, passed | Windows | "Fourth fresh-eyes trial" |
| 8 | 0.0.50, no git identity; identity step and build-time wording fixed | Windows | "Fifth fresh-eyes trial" |
| 9 | 0.1.0 in a `rust:latest` container on WSL2 | Linux | "Linux fresh-eyes trial" |
| 10 | 0.1.5, empty HOME and CARGO_HOME; friction listed | Windows | "Sixth fresh-eyes trial" |

