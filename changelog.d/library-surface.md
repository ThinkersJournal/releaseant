kind: supported library surface stated; unsafe code forbidden
---
`src/lib.rs` now says which modules are supported for library use and which are the command's own machinery; the crate forbids `unsafe` and warns on missing docs. New `examples/plan_order.rs`.
