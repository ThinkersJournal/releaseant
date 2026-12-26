kind: Tests
---
Tests for five claims that had none: that `--protection-branch` names the branch whose protection is read (and `main` is the default), that `git archive` is taken of the commit named by `--sha` and not of `HEAD`, and, from the README, the default time limits of git, gh, crane and cargo, the one-second wait between owner lookups, and that `--accept-held` is refused as an unknown argument (status 2).
