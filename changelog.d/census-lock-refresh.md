kind: docs: census written back, stale trial line fixed, lockfile refreshed
---
`docs/ADOPTION.md` open item 1 now carries the 2026-12-15 metadata census re-run (fuel, baracuda; `plan` only). `docs/PUBLISH-PLAN.md` no longer says a Linux stranger was never tried. `Cargo.lock` moves six transitive packages to their newest versions (`cc`, `find-msvc-tools`, `indexmap`, `openssl-macros`, `tar`, `zlib-rs`; `syn` 2.0.119 dropped). Verified: fmt, clippy `-D warnings`, `cargo +1.89 check --locked`, and the full `cargo test` all green.
