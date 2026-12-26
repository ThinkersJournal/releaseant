kind: Tests
---
A test that `git archive` is taken of the commit named by `--sha`, not of whatever `HEAD` is by then. It fails when the archive is taken of `HEAD` instead.
