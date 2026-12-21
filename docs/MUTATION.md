# Mutation record

What `cargo mutants` (one source file per run, `-j 1`, an empty `CARGO_HOME`, no token variables) reported, by mutant name. Run on branch `lane/c9-3-kill-before-uploaded` at 85d2b80e, 2026-12-20. A mutant is CAUGHT when the unmutated tests pass and a mutated tree fails one, MISSED when every test still passes, UNVIABLE when the mutant does not compile. Baseline failures are not results and are not listed.

Reading: a MISSED mutant says no test fails when that function body is replaced. It does not say the code is wrong.

## src/verify.rs

### CAUGHT (13)

- `src/verify.rs:33:5: replace extract_crate -> io::Result<PathBuf> with Ok(Default::default())`
- `src/verify.rs:64:5: replace verify_set -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![])`
- `src/verify.rs:64:5: replace verify_set -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![(String::new(), Ok(()))])`
- `src/verify.rs:64:5: replace verify_set -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![("xyzzy".into(), Ok(()))])`
- `src/verify.rs:79:5: replace verify_set_with -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![])`
- `src/verify.rs:79:5: replace verify_set_with -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![(String::new(), Ok(()))])`
- `src/verify.rs:79:5: replace verify_set_with -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![("xyzzy".into(), Ok(()))])`
- `src/verify.rs:100:5: replace verify_set_observed -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![])`
- `src/verify.rs:100:5: replace verify_set_observed -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![(String::new(), Ok(()))])`
- `src/verify.rs:100:5: replace verify_set_observed -> io::Result<Vec<(String, Result<(), String>)>> with Ok(vec![("xyzzy".into(), Ok(()))])`
- `src/verify.rs:120:69: delete ! in verify_set_observed`
- `src/verify.rs:123:21: replace + with - in verify_set_observed`
- `src/verify.rs:123:21: replace + with * in verify_set_observed`

### MISSED (0)

- none

### UNVIABLE (0)

- none

## src/cli.rs

No result yet: the run for this file is queued for a mutation slot. This section is filled in by the next PR that has it.

## src/artifacts_cmd.rs

### CAUGHT (10)

- `src/artifacts_cmd.rs:71:5: replace plan_packages -> Vec<&'a Package> with vec![]`
- `src/artifacts_cmd.rs:72:54: replace == with != in plan_packages`
- `src/artifacts_cmd.rs:82:5: replace check_mixed_flags -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:82:8: delete ! in check_mixed_flags`
- `src/artifacts_cmd.rs:107:5: replace resolve_target -> Result<Option<Target>, Box<dyn Error>> with Ok(None)`
- `src/artifacts_cmd.rs:150:9: replace Mixed::prepare -> Result<Option<Self>, Box<dyn Error>> with Ok(None)`
- `src/artifacts_cmd.rs:157:21: replace match guard req.execute with false in Mixed::prepare`
- `src/artifacts_cmd.rs:274:5: replace artifacts_only -> Result<bool, Box<dyn Error>> with Ok(true)`
- `src/artifacts_cmd.rs:274:5: replace artifacts_only -> Result<bool, Box<dyn Error>> with Ok(false)`
- `src/artifacts_cmd.rs:288:8: delete ! in artifacts_only`

### MISSED (9)

- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![])`
- `src/artifacts_cmd.rs:157:21: replace match guard req.execute with true in Mixed::prepare`
- `src/artifacts_cmd.rs:179:9: replace Mixed::tag -> &str with ""`
- `src/artifacts_cmd.rs:179:9: replace Mixed::tag -> &str with "xyzzy"`
- `src/artifacts_cmd.rs:198:9: replace Mixed::finish -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:217:9: replace <impl CrateStepHooks for Mixed>::before_crates -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:244:9: replace <impl CrateStepHooks for Mixed>::after_crates -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:299:9: delete field mode from struct Options expression in artifacts_only`
- `src/artifacts_cmd.rs:337:5: replace print_report with ()`

### UNVIABLE (8)

- `src/artifacts_cmd.rs:59:9: replace <impl Registry for NoCrates>::lookup -> Lookup with Default::default()`
- `src/artifacts_cmd.rs:62:9: replace <impl Registry for NoCrates>::upload -> Upload with Default::default()`
- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![(Default::default(), true)])`
- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![(Default::default(), false)])`
- `src/artifacts_cmd.rs:71:5: replace plan_packages -> Vec<&'a Package> with vec![Box::leak(Box::new(Default::default()))]`
- `src/artifacts_cmd.rs:107:5: replace resolve_target -> Result<Option<Target>, Box<dyn Error>> with Ok(Some(Default::default()))`
- `src/artifacts_cmd.rs:150:9: replace Mixed::prepare -> Result<Option<Self>, Box<dyn Error>> with Ok(Some(Default::default()))`
- `src/artifacts_cmd.rs:183:9: replace Mixed::inputs -> Inputs<'_> with Default::default()`

### Why the artifacts_cmd mutants were not given tests (2026-12-20)

The MISSED mutants sit in code that runs only with a real `gh` and `crane` and a real crates.io lookup: `Mixed::tag`, `Mixed::finish`, `before_crates`, `after_crates`, `print_report` (reached from an executed release), the `Options.mode` field of `artifacts_only` (an executed release), the `req.execute` guard of `Mixed::prepare` (a `publish` dry run asks crates.io, so a test of it is not hermetic: one manual dry run of a fixture crate printed `registry lookup failed ... is on the index but yanked` from the real index) and `NoCrates::versions` (never asked in the paths a test reaches). `$GH` and `$CRANE` can point at fakes, but the crate step of a mixed release also needs a registry injected into `pipeline::publish`, which does not exist yet. These nine are therefore recorded as untested by the offline suite, not as tested.

