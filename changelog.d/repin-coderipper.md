kind: Docs: CI portfolio check re-pinned to coderipper 0.52.0, stale trial-count remark fixed
---
The advisory `portfolio` job now calls coderipper's reusable workflow at `ccde62b9` (0.52.0; WSP-013 inverted, so an absent `docs/PATENT-SWEEP.md` is clean; this repo has none) instead of `467fd259`. `docs/PUBLISH-PLAN.md` no longer says the README count is behind. Verified: the workflow file exists at the new SHA on coderipper; CI run on the PR.
