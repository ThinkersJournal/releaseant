# ReleaseAnt

Ordered, verified, resumable publishing of Rust crates and workspaces to crates.io, with read-back.

**Status: early, pre-1.0.** Published on crates.io since 0.0.44; a breaking change bumps the second number. The hello-world
below is run in CI on Linux, Windows and macOS, and ten fresh-eyes runs of it by AI agents (not people; nine on Windows, one in a Linux container; each ended with the README's
commands matching, friction listed and fixed or left) are recorded one by one in `docs/PUBLISH-PLAN.md`; no human outside the project has tried it yet, so expect rough edges and report them.

## Hello

You have a git repository of crates and want them published in dependency order. After installing (see [Install](#install), further down), from inside the repository: three commands (the first only reads the commit's SHA), the last one a dry run that uploads nothing. They run on a small two-crate workspace, described under "The workspace those commands ran on" below the example (`sh examples/make-demo.sh` builds it in one step). `publish` also writes a ledger, the plain file that records each action; it is explained after that workspace.

ReleaseAnt works from a commit, never from your working tree, so it needs the commit's full SHA. Run it from
inside the repository (or add `--repo PATH`):

<!-- hello:begin -->
```console
$ SHA=$(git rev-parse HEAD)
$ releaseant plan --sha $SHA
releaseant-demo-core 0.1.0
releaseant-demo-app 0.1.0
$ releaseant publish --sha $SHA        # a dry run: packages and verifies each crate, uploads nothing
[00:00] packaging 2 crates
[00:01] verifying releaseant-demo-core (1 of 2)
[00:01] verified releaseant-demo-core 0.1.0
[00:02] verifying releaseant-demo-app (2 of 2)
[00:03] verified releaseant-demo-app 0.1.0
[00:03] run planned
[00:03] run finished: complete
releaseant-demo-core: would upload
releaseant-demo-app: would upload
dry run: nothing was uploaded (use --execute)
ledger: ./.releaseant/ledger.jsonl
```

`plan` is the order dependencies must go up in. `publish` packages the commit, builds every packaged
`.crate` the way a consumer would, and asks crates.io what is already there, but uploads nothing until you
add `--execute`. It needs network (the crates.io index) and builds every crate, so expect about the time
`cargo build` takes. A branch name is refused (exit 2), and says how to get the SHA:

```console
$ releaseant plan --sha main
error: not a full 40-hex commit SHA: "main" (get one with `git rev-parse main`)
```

### The workspace those commands ran on

In a new, empty directory, make a root `Cargo.toml` and two crates in directories of those names (`mkdir -p releaseant-demo-core/src releaseant-demo-app/src`), all three manifests as shown below, each crate with an empty
`src/lib.rs` and a `README.md` (any text), committed in git (`git init`, `git add -A`,
`git commit -m init`). On a machine with no git identity that last command stops with "Author identity unknown"; run
`git config user.name "Your Name"` and `git config user.email you@example.com` (inside this repository), then commit again. Or skip this: `sh examples/make-demo.sh` (in the repository and in the package source on crates.io; `cargo install` does not put it on your machine) builds exactly this workspace in `./releaseant-demo`, setting a repo-local identity only if you have none. What follows is what it writes:

```toml
# Cargo.toml
[workspace]
members = ["releaseant-demo-core", "releaseant-demo-app"]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"
repository = "https://github.com/example/releaseant-demo"
rust-version = "1.70"
keywords = ["demo"]
categories = ["development-tools"]
```

```toml
# releaseant-demo-core/Cargo.toml
[package]
name = "releaseant-demo-core"
description = "A demo crate"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
rust-version.workspace = true
keywords.workspace = true
categories.workspace = true
```

```toml
# releaseant-demo-app/Cargo.toml
[package]
name = "releaseant-demo-app"
description = "A demo crate that uses the other one"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
rust-version.workspace = true
keywords.workspace = true
categories.workspace = true

[dependencies]
releaseant-demo-core = { path = "../releaseant-demo-core", version = "0.1.0" }
```
<!-- hello:end -->

The ledger is a plain file, one JSON event per line, appended before each action. A dry run writes it too, so
`.releaseant/` shows up as untracked in `git status`. Commit it if you want the record in git, or add it to
`.gitignore`; ReleaseAnt does not mind either way.

One run at a time per ledger: `publish` and `yank` lock `<ledger>.lock` and a second one on the same ledger stops with
exit status 2 before it reads or writes the ledger. The system drops the lock when a run ends, even a killed one, so there
is nothing to delete. The lock is on this machine's file: it does not stop a run that uses another ledger or runs on
another machine.

`plan --exact` also packages the commit and takes the dependency order from the packaged manifests; if that differs
from the order `plan` gives (dependencies first, read from the commit's own manifests) it says where and exits 1.

## Before it uploads anything: the metadata check

Before anything is uploaded, `plan` checks every crate's publish
metadata. What crates.io refuses is an **error** and stops the plan: no `description`, neither `license` nor
`license-file`, more than five `keywords` or one it does not accept, a category that is not one of its slugs, a
`readme` or `license-file` that is not there. What it accepts without is a **warning**, listed and not stopping
anything: no `repository`, README, `keywords`, `categories` or `rust-version`; name the ones you want enforced with
`--require-metadata readme,keywords,rust-version`, or commit them once in a `releaseant.toml` at the repository
root (`[metadata]`, `require = ["readme", "keywords", "rust-version"]`), which is read from the commit being
published and adds to the flag. Every problem of every crate is listed at once, so a set never dies
half-published at the crate that lacked one. (A "set" here is all the crates of one plan, the crates one run publishes together.) ReleaseAnt also needs a dependency on a crate of the workspace
to name a `version` as well as a `path` (the demo's `releaseant-demo-app` does); a dependency without one is an error, because `cargo package` rejects it.

### A dependency that needs a newer Rust than the crate declares

A crate that says `rust-version = "1.70"` promises it builds on 1.70; if a dependency it cannot do without needs 1.85,
the promise is false and nothing says so until a user on 1.70 tries. `plan --check-rust-version` (and `publish
--check-rust-version`, which asks before the ledger is opened or anything is built) reads the `rust_version` the
index records for every published version and compares. It is an error (`RUST-VERSION`, exit 4) when no live version
that satisfies the requirement fits, or when a crate of the same set declares a newer one. It is only a `note` when the
newest match is too new but an older match fits, since a resolver that respects `rust-version` will find that one, and
for a dependency limited to a target. Dev and optional dependencies are skipped, a version that declares nothing is taken
to fit, and a crate that declares no `rust-version` promises nothing and is skipped (`--require-metadata rust-version`
makes that a requirement). Off unless you ask; it only reads the index.

### A crate name someone else owns

crates.io refuses a new crate whose name is taken by another owner only at upload, in the middle of a set.
`plan --check-names` asks first. For every crate whose planned version is not on the registry yet it reads the
sparse index (no such crate: free) and, for a name that exists, crates.io's owners list. Name whose crates are
yours with `--owner LOGIN` (repeatable; a user such as `ciresnave` or a team such as `github:org:team`) or
`[names]` `owners = ["ciresnave"]` in `releaseant.toml`; a name with at least one of your owners is fine, a name with
none is `NAME TAKEN` and the command exits 4. `publish --check-names` (same flags) does the same before anything is built or
uploaded, and is off unless you ask. A lookup that fails is `UNKNOWN` and refuses the same way, never
"free". Without any owner named it stops with exit 2 rather than call every existing name taken. It only reads, and
waits a second between owner requests, as crates.io asks.

## Installers and container images beside the crates

A commit can declare `[[artifact]]` tables in `releaseant.toml`: a file for a GitHub release, or an OCI image layout
directory for a registry. Something else builds them; ReleaseAnt checks each against its declared SHA-256, uploads,
reads it back by hash, never overwrites, and tags last.

```toml
[[artifact]]
name   = "demo-installer"
kind   = "file"
path   = "dist/demo.msi"                  # relative to --artifacts-dir
sha256 = "<64 lowercase hex>"             # or: sums = "dist/SHA256SUMS"
target = "github-release"

[[artifact]]
name      = "demo-image"
kind      = "image"
source    = "dir:dist/demo-oci"           # an OCI image layout directory
digest    = "sha256:<64 lowercase hex>"   # or: sums = "dist/SHA256SUMS"
target    = "ghcr.io/example/demo"
tags      = ["0.1.0"]
platforms = ["linux/amd64"]
```

`plan` lists them. A real `publish` of such a commit needs `--artifacts-dir DIR`, `--tag` and the whole plan (no
`--only` or `--exclude`): artifacts are staged first, then the crates go up, then images are tagged, the git tag is
made and the draft release is published. `--artifacts-only` skips the crates; `--crates-only` skips the artifacts.
Files need `gh`, images need `crane`. This path is newer than crate publishing: no real mixed release has been run,
and pushing to Docker Hub has not been tried (`docs/ARTIFACTS-DESIGN.md` in the repository).

## After a minor bump: `cite-update`

Once a new `X.Y` is published, `releaseant cite-update --old 0.1 --new 0.2 --served 0.1.4` finds what still cites the
old one for your own crates (dependency requirements, `name@X.Y`, docs.rs links) and prints a patch. `--served` is
the version the registry served before the bump. Nothing is written without `--apply`; history files, quotes and
narration are listed as refused, not edited.

## Install

From crates.io (Rust 1.89 or newer). On Linux the build also needs the OpenSSL headers and `pkg-config` (Debian and
Ubuntu: `libssl-dev pkg-config`):

```console
cargo install releaseant
```

Or from a clone or an unpacked package (the build takes one to a few minutes, 59 s and 124 s on 2 jobs in two trials; `cargo install` puts the binary in
`~/.cargo/bin`, which rustup already put on your `PATH`):

```console
git clone https://github.com/ThinkersJournal/releaseant
cd releaseant            # or the unpacked package's directory
cargo install --path .
```

## Publishing for real

```console
releaseant publish --sha $SHA --execute
```

- cargo finds your crates.io token (`cargo login`, or `CARGO_REGISTRY_TOKEN`); ReleaseAnt never reads or stores it.
- If crates.io rate-limits you, it waits the time the server asks for (up to `--max-wait` seconds, default 3600)
  and then stops with the run resumable. **Run the same command again to resume**: it skips what this tool already
  uploaded from this commit and continues. A version that is on the index but that the ledger does not show this
  tool uploading from this commit is reported as `HELD` (the registry holds that version and it is not ours to overwrite) and the run stops (someone else's publish, or a lost
  ledger); the stop says whether the registry's `.crate` is byte-identical to your package (a difference does not prove
  different code). `--accept-held` does not exist.
  A crate published by hand (for example with `cargo publish -p`) will hold a later run for that crate and
  version. To go on, the release owner (whoever decides what goes up) adds one line to the ledger (`.releaseant/ledger.jsonl`) after checking that the
  registry's copy is ours (compare its index checksum with a `cargo package` of that commit), naming the commit
  being published:
  `{"ts":"<UTC>","run":"manual","sha":"<40-hex>","crate":"NAME","version":"X.Y.Z","event":"visible","detail":"published by hand; checked by <who>: <proof>"}`.
  Nobody else adds that line.
- After each upload it reads the index back and compares the checksum with what it uploaded.
  `releaseant readback --sha $SHA` asks the same question later.
- `releaseant yank NAME VERSION --reason kind:text --ledger FILE` yanks a version it published, with the reason
  recorded (dry run unless `--execute`).

`publish --execute` refuses a commit that is not the tip of origin's default branch (asked of origin itself, so an
unreachable origin is a refusal too) and exits with status 2; `--allow-not-tip` overrides it. A dry run is not checked.

Two guards for an unattended release, both off by default. `--require-green` waits for the CI runs on the commit to
finish (`gh run list`; `--github OWNER/NAME` if origin is not a GitHub URL, `--ci-wait` seconds, default 2700) and
refuses unless every one succeeded: exit status 3 if a run failed or was cancelled, 4 if CI gave no answer in time. No
runs at all is not green. Which checks count: by default the ones branch protection of `main` requires
(`--protection-branch`), read from the forge, so a self-hosted run that does not gate the merge cannot hold a release
up; `--require-checks A,B` names them instead. Names are JOB names, as branch protection lists them, not workflow
names: Fuel's workflow `checkpoint-tests` has the job `Qwen3.5-0.8B Gated DeltaNet oracles (self-hosted)`, and
`--require-checks checkpoint-tests` reads as absent (exit 4), not as that workflow's result.
Either way it fails closed: a named check that is absent or unfinished is exit 4, one that failed is exit 3, every
other run is ignored. If protection requires nothing or cannot be read, every run on the commit is judged, as before,
and a line printed first says which rule ran. `--retries N` (with `--execute`; `--retry-pause` seconds, default 120) runs again after any
failure, up to N more times, and stops only when the index, asked afresh, lists every crate of the plan at its version
and not yanked; the run's own word is not enough. A version someone else put on the registry (held) or a checksum
that differs stops it at once, because running again cannot fix those.

A resume or a `--retries` run does not build again what the ledger already shows as verified at the same commit
in the last 12 hours (`--reuse-verified-hours N`; 0 verifies everything every time): the crate is recorded as `verified`
with `carried over, not built again: run <id> at <time>`, and the progress line says how many were carried over.
The first run at a commit always builds every crate.

One ledger holds one plan per commit: after a run of the whole plan, a run at the same commit that changes the plan (`--exclude`, `--only`) is refused with `the ledger has a run at this commit with a different plan`. After a dry run, use a different ledger (`--ledger FILE`) or remove `.releaseant/` to start that run (only if every run in it was a dry run; after a real run the ledger is the record of what was uploaded, so keep it).

Tag the release in git in the same action: add `--tag` (`releaseant publish --sha $SHA --execute --tag`). Once every
crate is on the registry it creates an annotated `v<version>` on exactly that commit, pushes only that tag to
`origin` and reads it back. It refuses a commit that is on no origin branch and never moves an existing tag; a
second run finds it already tagged. When the crates are at several versions, say which one with
`--tag-version 0.32.0`; a run with `--exclude` is not tagged. A run with `--only` has no project tag (it would claim more than was published): each selected crate that is on the registry gets its own annotated `<crate>-v<version>` (`releaseant tag --sha $SHA --crate NAME --version V` does the same on its own), and the project's `v<version>` comes from the full run that finishes the set. Without `--execute` it only checks that the tag
could be made. `releaseant tag --sha $SHA --version 0.1.0 [--execute]` does the same on its own.

Leave a crate out on purpose, with the reason recorded in the ledger (crates that need it still need it on the
registry): `--exclude NAME --exclude-reason "waits for the other project's release"`. Skip the pre-upload build for
one crate that cannot build on this machine: `--no-verify-crate NAME --reason "needs CUDA"` (it is checked as a
consumer after upload instead).

`releaseant verify --sha $SHA --only NAME` (repeatable) builds just the named crates; the rest of the set is still
packaged and patched in. If a build fails with `os error 206` on Windows, a compiler wrapper such as sccache may be
the cause: run again with `RUSTC_WRAPPER` set to an empty value.

## Time limits and prompts

Every `git`, `gh`, `crane` and `cargo` process that ReleaseAnt starts gets no input and has a time limit. At the limit it is killed, with the processes it started, and the command reports which one did not finish. A `cargo publish` killed this way may already have uploaded, so the run stops instead of retrying, and the next run asks the index first.

| Process | Limit (seconds) | Variable |
|---|---|---|
| `git` | 600 | `RELEASEANT_GIT_TIMEOUT_SECS` |
| `gh` | 1800 | `RELEASEANT_GH_TIMEOUT_SECS` |
| `crane` | 3600 | `RELEASEANT_CRANE_TIMEOUT_SECS` |
| `cargo` | 7200 | `RELEASEANT_CARGO_TIMEOUT_SECS` |

`git` and `gh` are told not to prompt (`GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`, `GH_PROMPT_DISABLED=1`), so a missing credential is an error. `ssh` can still ask for a key passphrase on the terminal; load the key into an agent first, or the time limit ends the wait.

## What it checks that a hand-written loop usually does not

- Dependencies go first, including versioned dev-dependencies; a cycle is an error that names its members.
- The files come from `git archive` of the SHA, not your working tree.
- Each package is extracted and built before anything is uploaded.
- A dependency outside the set that is not on the registry stops the run before anything is written.
- A registry lookup that fails stops the run; it is never read as "not published".
- Publish metadata the registry refuses (see Hello) stops the run before anything is written, with every problem
  listed; the quality fields it accepts without are warnings, and `--require-metadata` makes them errors.

Exit statuses, the ledger format and upgrade notes: `docs/REFERENCE.md`.

More, in the clone: `docs/DESIGN.md` (how it works and why), `ROADMAP.md`, `CHANGELOG.md`.

Part of the ant family of shared building blocks. Licensed under MIT OR Apache-2.0.
