# Trusted Publishing: design note (ADOPTION open item 2)

Status: **design only. Nothing here is built, and nothing was run against crates.io.** Written 2026-12-16 at
`origin/main` `2534691`. Sources are named per claim; "UNVERIFIED" means read nowhere by this lane.

## What it is (read, not run)

crates.io Trusted Publishing lets a CI job exchange its OIDC identity for a short-lived registry token instead of a
stored secret ([RFC 3691](https://rust-lang.github.io/rfcs/3691-trusted-publishing-cratesio.html), which says the
access token is typically valid for less than an hour;
[the action](https://github.com/rust-lang/crates-io-auth-action), which mints it and needs `id-token: write` on the
job). `cargo publish` does not do the exchange itself; the action sets a token that cargo then finds in the
environment. The exact lifetime and which crate states may use it (a crate's first publish, for one) are UNVERIFIED:
read the crates.io docs before building.

## What ReleaseAnt already does that fits

- It never reads or stores a token; cargo finds `CARGO_REGISTRY_TOKEN` (ADOPTION item 2). A token minted by the action
  in the same job is found the same way, so **no code change is needed to publish with one.**
- The verification build runs without registry tokens in its environment (ROADMAP C4, `src/cargo.rs`), so a minted
  token reaches only the upload step.

## What does not fit yet (the design work)

1. **Lifetime against run length.** Measured runs: baracuda 73 crates 69 min 46 s; Fuel 43 crates 46 to 62 min; one
   Fuel verify alone 3 h 17 min (ADOPTION, "What has run for real"). A token valid under an hour can expire inside a
   run. Options: (a) mint again before each crate's upload (the action runs once per step, so this means a wrapper
   step or splitting the run with `--only`); (b) rely on `resume` (a run that dies on an expired token is resumed
   with a fresh token; the ledger and read-back make that safe). Recommendation: (b) first, because it needs no
   code, with `--retries` unused for this case; measure before building (a).
2. **The ledger must outlive the job.** A hosted runner starts empty. `--ledger FILE` exists; the job must restore it
   (cache or artifact) before `resume` and save it after, or a resumed job re-plans from the registry alone.
   `plan --exact` and the held-version check (DESIGN section 17) already refuse to guess when a registry holds a
   version without our upload, so a lost ledger fails closed, not open.
3. **Verification belongs before the token.** Order the job: `verify` (no token), then mint, then `publish`. A
   multi-hour `verify` must not sit inside the token's life.
4. **Who may trigger it.** The trust relationship names a repository and workflow; a workflow that runs `publish
   --execute` must be one only maintainers can start. This is a repository setting, not ReleaseAnt's.

## Not decided

- Whether to add a documented workflow example to `docs/` (no consumer has asked; rule 6.31 gives no row).
- Anything needing a live crates.io run: those wait for the PM's window (HANDOFF). This note makes no measurement.
