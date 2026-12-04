# Security policy

Report vulnerabilities privately through GitHub private vulnerability reporting on this repository. Do not open a public issue for a vulnerability.

## What a run trusts and executes

- **The commit you name is trusted code.** `cargo` compiles it, so its build scripts and procedural macros, and those of every dependency, run on your machine as you. Verifying a package is not a sandbox. Do not run ReleaseAnt on a commit you would not build.
- **Registry token variables.** `CARGO_REGISTRY_TOKEN` and `CARGO_REGISTRIES_<NAME>_TOKEN` are removed from the environment of the verification build and of the consumer check. A workspace whose build needs one of them to fetch from a private registry will fail there.
- **Where the token is still reachable.** `cargo publish` builds the package again before it uploads, with your environment. A credentials file in `CARGO_HOME`, a credential provider and other secrets in the environment are readable by any build step in any stage. Publish from a machine or job that holds nothing the build should not see, with a token scoped to the crates being published.
- **Programs started.** `git`, `cargo`, `gh` and `crane` are found on `PATH`, or named by `CARGO`, `RELEASEANT_GH`, `GH` and `CRANE`. Whoever controls those controls the run.
- **Files from the repository.** `releaseant.toml` and `Cargo.toml` are read from the commit being published.

## Supported versions

The latest release line receives security fixes. An older line receives a backport when the backport is small. When it is not, we do not attempt it: the advisory says that line is not fixed and recommends upgrading. No support period is promised.
