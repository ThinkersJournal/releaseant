kind: Tests and dependencies
---
Test: `tests/mixed_fake_crane.rs` drives `Mixed::after_crates` with a declared image and a fake `crane` (`$CRANE`) that reports the digest absent; promotion must fail. `docs/MUTATION.md` records the cargo-mutants result for that function. Dependencies (Cargo.lock only, all transitive): block-buffer 0.12.3, cc 1.15.0, libc 0.2.192, openssl 0.10.83, openssl-sys 0.9.119, rustix 1.1.7.
