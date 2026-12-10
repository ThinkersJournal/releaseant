kind: dependencies updated; serde moved off yanked 1.0.229
---
`serde` 1.0.229 has been yanked, so the minimum is now 1.0.230. The other dependencies are updated to their newest
releases, with these manifest minimums raised: `clap` 4.6.10, `flate2` 1.1.11, `serde_json` 1.0.157, `sha2` 0.11.3,
`toml` 1.2.3, `ureq` 3.6.0. `Cargo.lock` is refreshed to match. No source changes; the minimum Rust version stays 1.89.
