kind: Tests
---
`--crates-only` is pinned by a test that says so: a real run on a commit with a declared artifact publishes the crate once, stages no artifact, leaves the forge untouched and makes no tag. Before, only an unrelated held-ledger test failed when `--crates-only` stopped skipping the artifacts.
