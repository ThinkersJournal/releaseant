kind: `plan --exact`
---
`plan --exact` packages the commit and takes the dependency edges from the packaged manifests. Where they differ from the usual rule it prints the difference, orders by the packaged edges and exits 1.
