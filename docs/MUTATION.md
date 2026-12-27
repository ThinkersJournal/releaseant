# Mutation record

What `cargo mutants` reported, by mutant name: one source file per run, `-j 1`, an empty `CARGO_HOME`, no token variables. CAUGHT: the unmutated tests pass and a mutated tree fails one. MISSED: every test still passes with the mutation. UNVIABLE: the mutant does not compile. A baseline failure (the tests failing in the unmutated copy) is not a result and is not listed. A MISSED mutant says no test fails when that code is replaced; it does not say the code is wrong.

Runs: 2026-12-20 on 85d2b80e (`verify.rs`, `artifacts_cmd.rs`, `cli.rs` on `main` 8960cfb), 2026-12-23 on the tree of this change (`cli.rs`, `artifacts_cmd.rs`).

## src/verify.rs

13 mutants, 13 caught.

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

98 mutants: 85 caught, 3 missed, 10 unviable (tree of this change). Before the tests of this change, `cli.rs` on `main` (8960cfb) gave 94 mutants: 49 caught, 37 missed, 8 unviable; the 37 are the `real_main`, `refused_rust_version`, `refused_names`, `tag_after_publish`, `tag_selected`, `record_tag`, `project_name`, `unless_dry` and `IndexRegistry` mutants that `tests/publish_e2e.rs` and the `cli::tests` unit tests now catch.

### CAUGHT (85)

- `src/cli.rs:67:9: replace MetadataPolicy::set -> Result<BTreeSet<String>, Box<dyn std::error::Error>> with Ok(BTreeSet::new())`
- `src/cli.rs:67:9: replace MetadataPolicy::set -> Result<BTreeSet<String>, Box<dyn std::error::Error>> with Ok(BTreeSet::from_iter([String::new()]))`
- `src/cli.rs:67:9: replace MetadataPolicy::set -> Result<BTreeSet<String>, Box<dyn std::error::Error>> with Ok(BTreeSet::from_iter(["xyzzy".into()]))`
- `src/cli.rs:78:5: replace print_warnings with ()`
- `src/cli.rs:321:9: replace <impl std::fmt::Display for ExitWith>::fmt -> std::fmt::Result with Ok(Default::default())`
- `src/cli.rs:339:5: replace refused_rust_version_with -> Result<Option<ExitWith>, Box<dyn std::error::Error>> with Ok(None)`
- `src/cli.rs:342:32: replace == with != in refused_rust_version_with`
- `src/cli.rs:350:16: replace > with == in refused_rust_version_with`
- `src/cli.rs:350:16: replace > with < in refused_rust_version_with`
- `src/cli.rs:350:16: replace > with >= in refused_rust_version_with`
- `src/cli.rs:381:5: replace refused_names_with -> Result<Option<ExitWith>, ExitWith> with Ok(None)`
- `src/cli.rs:406:13: replace += with -= in refused_names_with`
- `src/cli.rs:406:13: replace += with *= in refused_names_with`
- `src/cli.rs:408:13: replace > with == in refused_names_with`
- `src/cli.rs:408:13: replace > with < in refused_names_with`
- `src/cli.rs:408:13: replace > with >= in refused_names_with`
- `src/cli.rs:424:5: replace require_green -> Result<(), ExitWith> with Ok(())`
- `src/cli.rs:483:5: replace work_dir -> PathBuf with Default::default()`
- `src/cli.rs:491:5: replace run_id -> String with String::new()`
- `src/cli.rs:491:5: replace run_id -> String with "xyzzy".into()`
- `src/cli.rs:505:5: replace run -> ExitCode with Default::default()`
- `src/cli.rs:511:5: replace run_code -> u8 with 0`
- `src/cli.rs:511:5: replace run_code -> u8 with 1`
- `src/cli.rs:526:21: delete match arm Some(PipelineError::NamesRefused(_) | PipelineError::RustVersion(_)) in run_code`
- `src/cli.rs:536:5: replace real_main -> Result<bool, Box<dyn std::error::Error>> with Ok(true)`
- `src/cli.rs:536:5: replace real_main -> Result<bool, Box<dyn std::error::Error>> with Ok(false)`
- `src/cli.rs:559:35: delete ! in real_main`
- `src/cli.rs:559:72: replace == with != in real_main`
- `src/cli.rs:565:35: delete ! in real_main`
- `src/cli.rs:565:72: replace == with != in real_main`
- `src/cli.rs:576:41: delete ! in real_main`
- `src/cli.rs:596:22: replace && with || in real_main`
- `src/cli.rs:623:16: delete ! in real_main`
- `src/cli.rs:640:33: replace == with != in real_main`
- `src/cli.rs:660:47: replace && with || in real_main`
- `src/cli.rs:660:35: replace && with || in real_main`
- `src/cli.rs:672:61: delete ! in real_main`
- `src/cli.rs:672:91: replace == with != in real_main`
- `src/cli.rs:678:50: replace && with || in real_main`
- `src/cli.rs:678:33: delete ! in real_main`
- `src/cli.rs:678:53: delete ! in real_main`
- `src/cli.rs:741:24: replace && with || in real_main`
- `src/cli.rs:741:27: delete ! in real_main`
- `src/cli.rs:765:38: replace != with == in real_main`
- `src/cli.rs:768:30: replace != with == in real_main`
- `src/cli.rs:776:32: delete ! in real_main`
- `src/cli.rs:786:17: delete field mode from struct Options expression in real_main`
- `src/cli.rs:809:32: replace && with || in real_main`
- `src/cli.rs:812:38: replace || with && in real_main`
- `src/cli.rs:812:41: delete ! in real_main`
- `src/cli.rs:842:63: replace > with == in real_main`
- `src/cli.rs:842:63: replace > with < in real_main`
- `src/cli.rs:867:20: delete ! in real_main`
- `src/cli.rs:873:38: replace == with != in real_main`
- `src/cli.rs:920:16: delete ! in real_main`
- `src/cli.rs:930:17: replace && with || in real_main`
- `src/cli.rs:930:42: replace || with && in real_main`
- `src/cli.rs:930:55: replace && with || in real_main`
- `src/cli.rs:930:46: delete ! in real_main`
- `src/cli.rs:932:17: replace || with && in real_main`
- `src/cli.rs:931:26: delete ! in real_main`
- `src/cli.rs:946:81: replace && with || in real_main`
- `src/cli.rs:946:68: replace && with || in real_main`
- `src/cli.rs:956:36: replace && with || in real_main`
- `src/cli.rs:956:26: replace && with || in real_main`
- `src/cli.rs:1078:5: replace describe -> String with String::new()`
- `src/cli.rs:1078:5: replace describe -> String with "xyzzy".into()`
- `src/cli.rs:1097:5: replace describe_tag -> String with String::new()`
- `src/cli.rs:1097:5: replace describe_tag -> String with "xyzzy".into()`
- `src/cli.rs:1108:5: replace project_name -> String with String::new()`
- `src/cli.rs:1108:5: replace project_name -> String with "xyzzy".into()`
- `src/cli.rs:1129:5: replace tag_after_publish -> bool with true`
- `src/cli.rs:1129:5: replace tag_after_publish -> bool with false`
- `src/cli.rs:1129:8: delete ! in tag_after_publish`
- `src/cli.rs:1132:18: replace && with || in tag_after_publish`
- `src/cli.rs:1132:21: delete ! in tag_after_publish`
- `src/cli.rs:1173:18: replace == with != in tag_after_publish`
- `src/cli.rs:1193:5: replace tag_selected -> bool with true`
- `src/cli.rs:1193:5: replace tag_selected -> bool with false`
- `src/cli.rs:1228:22: replace == with != in tag_selected`
- `src/cli.rs:1246:5: replace unless_dry -> &'static str with ""`
- `src/cli.rs:1246:5: replace unless_dry -> &'static str with "xyzzy"`
- `src/cli.rs:1251:5: replace record_tag with ()`
- `src/cli.rs:1274:9: replace <impl Registry for IndexRegistry>::versions -> Result<Vec<(semver::Version, bool)>, String> with Ok(vec![])`
- `src/cli.rs:1278:9: replace <impl Registry for IndexRegistry>::version_infos -> Result<Vec<crate::registry::VersionInfo>, String> with Ok(vec![])`

### MISSED (3)

- `src/cli.rs:331:5: replace refused_rust_version -> Result<Option<ExitWith>, Box<dyn std::error::Error>> with Ok(None)`
- `src/cli.rs:366:5: replace refused_names -> Result<Option<ExitWith>, ExitWith> with Ok(None)`
- `src/cli.rs:842:63: replace > with >= in real_main`

### UNVIABLE (10)

- `src/cli.rs:74:5: replace stderr_progress -> crate::progress::ProgressSink with Default::default()`
- `src/cli.rs:331:5: replace refused_rust_version -> Result<Option<ExitWith>, Box<dyn std::error::Error>> with Ok(Some(Default::default()))`
- `src/cli.rs:339:5: replace refused_rust_version_with -> Result<Option<ExitWith>, Box<dyn std::error::Error>> with Ok(Some(Default::default()))`
- `src/cli.rs:366:5: replace refused_names -> Result<Option<ExitWith>, ExitWith> with Ok(Some(Default::default()))`
- `src/cli.rs:381:5: replace refused_names_with -> Result<Option<ExitWith>, ExitWith> with Ok(Some(Default::default()))`
- `src/cli.rs:1270:9: replace <impl Registry for IndexRegistry>::lookup -> Lookup with Default::default()`
- `src/cli.rs:1274:9: replace <impl Registry for IndexRegistry>::versions -> Result<Vec<(semver::Version, bool)>, String> with Ok(vec![(Default::default(), true)])`
- `src/cli.rs:1274:9: replace <impl Registry for IndexRegistry>::versions -> Result<Vec<(semver::Version, bool)>, String> with Ok(vec![(Default::default(), false)])`
- `src/cli.rs:1278:9: replace <impl Registry for IndexRegistry>::version_infos -> Result<Vec<crate::registry::VersionInfo>, String> with Ok(vec![Default::default()])`
- `src/cli.rs:1282:9: replace <impl Registry for IndexRegistry>::upload -> crate::registry::Upload with Default::default()`

## src/artifacts_cmd.rs

27 mutants: 17 caught, 2 missed, 8 unviable (tree of this change). Before: 10 caught, 9 missed, 8 unviable on 85d2b80e.

### CAUGHT (17)

- `src/artifacts_cmd.rs:71:5: replace plan_packages -> Vec<&'a Package> with vec![]`
- `src/artifacts_cmd.rs:72:54: replace == with != in plan_packages`
- `src/artifacts_cmd.rs:82:5: replace check_mixed_flags -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:82:8: delete ! in check_mixed_flags`
- `src/artifacts_cmd.rs:107:5: replace resolve_target -> Result<Option<Target>, Box<dyn Error>> with Ok(None)`
- `src/artifacts_cmd.rs:150:9: replace Mixed::prepare -> Result<Option<Self>, Box<dyn Error>> with Ok(None)`
- `src/artifacts_cmd.rs:157:21: replace match guard req.execute with true in Mixed::prepare`
- `src/artifacts_cmd.rs:157:21: replace match guard req.execute with false in Mixed::prepare`
- `src/artifacts_cmd.rs:179:9: replace Mixed::tag -> &str with ""`
- `src/artifacts_cmd.rs:179:9: replace Mixed::tag -> &str with "xyzzy"`
- `src/artifacts_cmd.rs:198:9: replace Mixed::finish -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:217:9: replace <impl CrateStepHooks for Mixed>::before_crates -> Result<(), String> with Ok(())`
- `src/artifacts_cmd.rs:274:5: replace artifacts_only -> Result<bool, Box<dyn Error>> with Ok(true)`
- `src/artifacts_cmd.rs:274:5: replace artifacts_only -> Result<bool, Box<dyn Error>> with Ok(false)`
- `src/artifacts_cmd.rs:288:8: delete ! in artifacts_only`
- `src/artifacts_cmd.rs:299:9: delete field mode from struct Options expression in artifacts_only`
- `src/artifacts_cmd.rs:337:5: replace print_report with ()`

### MISSED (2)

- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![])`
- `src/artifacts_cmd.rs:244:9: replace <impl CrateStepHooks for Mixed>::after_crates -> Result<(), String> with Ok(())`

### UNVIABLE (8)

- `src/artifacts_cmd.rs:59:9: replace <impl Registry for NoCrates>::lookup -> Lookup with Default::default()`
- `src/artifacts_cmd.rs:62:9: replace <impl Registry for NoCrates>::upload -> Upload with Default::default()`
- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![(Default::default(), true)])`
- `src/artifacts_cmd.rs:65:9: replace <impl Registry for NoCrates>::versions -> Result<Vec<(Version, bool)>, String> with Ok(vec![(Default::default(), false)])`
- `src/artifacts_cmd.rs:71:5: replace plan_packages -> Vec<&'a Package> with vec![Box::leak(Box::new(Default::default()))]`
- `src/artifacts_cmd.rs:107:5: replace resolve_target -> Result<Option<Target>, Box<dyn Error>> with Ok(Some(Default::default()))`
- `src/artifacts_cmd.rs:150:9: replace Mixed::prepare -> Result<Option<Self>, Box<dyn Error>> with Ok(Some(Default::default()))`
- `src/artifacts_cmd.rs:183:9: replace Mixed::inputs -> Inputs<'_> with Default::default()`

### The remaining MISSED mutants

- `NoCrates::versions -> Ok(vec![])`: an artifacts-only release never asks the crate registry (`lookup` and `upload` of the same type are unviable or caught); reasoned, not proven, to be equivalent.
- `Mixed::after_crates -> Ok(())`: the test of `Mixed` had a file artifact only, and promotion acts on images. `tests/mixed_fake_crane.rs` now declares an image and points `$CRANE` at a fake that says the digest is not in the repository, so `after_crates` must fail. `cargo mutants --file src/artifacts_cmd.rs --re after_crates` on that tree: 2 mutants tested, 2 caught (`after_crates` returning `Ok(())`, and the `mode` field deleted from the `Options` expression in `artifacts_only`); the unmutated baseline passed.
- `real_main` `reuse_verified_hours > 0` replaced by `>= 0`: not equivalent after all. A window of `Some(0)` still carries a verification stamped in the same second as the run (`pipeline.rs`, the boundary row). The conversion is now its own function, `reuse_window`, with a test; see "The reruns" below.
- `refused_rust_version` and `refused_names` returning `Ok(None)` in their wrappers: caught in the rerun below.

## src/crates_io.rs (the loopback index override)

`cargo mutants --file src/crates_io.rs --re 'loopback_index_override|index_url'` on 5175d38 (2026-12-24), unmutated baseline passed: 15 mutants, 14 caught, 0 missed, 1 unviable. The same functions were also shown by hand: a `starts_with`-only check fails `only_a_loopback_host_and_port_overrides_the_index`, which lists 8 wrongly accepted values.

### CAUGHT (14)

- `src/crates_io.rs:29:5: replace loopback_index_override -> Option<&str> with None`
- `src/crates_io.rs:29:5: replace loopback_index_override -> Option<&str> with Some("")`
- `src/crates_io.rs:29:5: replace loopback_index_override -> Option<&str> with Some("xyzzy")`
- `src/crates_io.rs:32:40: replace || with && in loopback_index_override`
- `src/crates_io.rs:32:25: replace == with != in loopback_index_override`
- `src/crates_io.rs:32:48: replace == with != in loopback_index_override`
- `src/crates_io.rs:33:35: replace && with || in loopback_index_override`
- `src/crates_io.rs:33:15: replace && with || in loopback_index_override`
- `src/crates_io.rs:33:18: delete ! in loopback_index_override`
- `src/crates_io.rs:41:5: replace index_url_for -> (String, bool) with (String::new(), true)`
- `src/crates_io.rs:41:5: replace index_url_for -> (String, bool) with ("xyzzy".into(), true)`
- `src/crates_io.rs:41:5: replace index_url_for -> (String, bool) with ("xyzzy".into(), false)`
- `src/crates_io.rs:51:5: replace index_url -> String with String::new()`
- `src/crates_io.rs:51:5: replace index_url -> String with "xyzzy".into()`

### UNVIABLE (1)

- `src/crates_io.rs:41:5: replace index_url_for -> (String, bool) with (String::new(), false)`

## The reruns

All on 5175d38 (2026-12-25), each from its own copy of the tree with a fresh build directory.

- `refused_rust_version`, `refused_names` and their `_with` functions: 18 mutants, 14 caught, 0 missed, 4 unviable (the four `Ok(Some(Default::default()))` replacements). Both wrappers' `Ok(None)` mutants are among the caught.
- The `>` in the reuse-window test of `real_main` (4 mutants): 3 caught (deleting the `mode` field, `>` to `==`, `>` to `<`) and 1 missed (`>` to `>=`), baseline passed. The missed one is the case above; `reuse_window` and `cli::tests::zero_reuse_hours_is_no_window_and_other_values_are_hours` were added for it, and in a copy of that tree `>` to `>=` and `>` to `==` each fail that test by name.
- An earlier attempt of the `cli.rs` rerun failed its unmutated baseline (`cargo::tests::a_real_cargo_run_yields_its_status_lines_with_offsets`, "The directory name is invalid"). The cause was a build directory kept from an earlier copy of the tree, whose test binaries had the deleted copy's path baked in. With a fresh build directory the same test passes without being skipped. That attempt is not a result.
