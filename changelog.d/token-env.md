kind: registry tokens hidden from the verification build; security note
---
`CARGO_REGISTRY_TOKEN` and `CARGO_REGISTRIES_<NAME>_TOKEN` are no longer passed to the verification build or the consumer check. `cargo publish`'s own build before upload still has them, as does anything that can read the credentials file. `SECURITY.md` now says what a run trusts and executes.

Verified: `tests/token_env_cli.rs` failed before the fix (the build script saw the dummy token) and passes after, with a canary variable as its control.
