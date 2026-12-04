//! `plan --exact` (DESIGN section 2): the dependency edges read from each packaged manifest, to
//! check the cheap rule the plan is normally made with.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

use flate2::read::GzDecoder;

use crate::plan::{Plan, PlanError};
use crate::verify::PackagedCrate;

/// The plan names every table of `manifest` depends on, whatever the kind or target.
fn edges_in(manifest: &str, own: &str, names: &BTreeSet<&str>) -> io::Result<BTreeSet<String>> {
    let invalid = |e: toml::de::Error| io::Error::new(io::ErrorKind::InvalidData, e.to_string());
    let root: toml::Table = toml::from_str(manifest).map_err(invalid)?;
    let targets = root
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|t| t.values().filter_map(toml::Value::as_table));
    let mut found = BTreeSet::new();
    for table in std::iter::once(&root).chain(targets) {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = table.get(kind).and_then(toml::Value::as_table) else {
                continue;
            };
            for (key, spec) in deps {
                // A renamed dependency names its crate in `package`.
                let name = spec
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(key);
                if names.contains(name) && !(name == own && kind == "dev-dependencies") {
                    found.insert(name.to_owned());
                }
            }
        }
    }
    Ok(found)
}

fn manifest_of(packaged: &PackagedCrate) -> io::Result<String> {
    let file = std::fs::File::open(&packaged.crate_file)?;
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        // `name-version/Cargo.toml`, not a manifest further down.
        if path.components().count() == 2 && path.ends_with("Cargo.toml") {
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            return Ok(text);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: no Cargo.toml inside", packaged.crate_file.display()),
    ))
}

/// The edges of every packaged crate of `plan`.
pub(crate) fn packaged_edges(
    plan: &Plan,
    packaged: &[PackagedCrate],
) -> io::Result<BTreeMap<String, BTreeSet<String>>> {
    let names = plan.order.iter().map(|c| c.name.as_str()).collect();
    packaged
        .iter()
        .map(|p| Ok((p.name.clone(), edges_in(&manifest_of(p)?, &p.name, &names)?)))
        .collect()
}

/// The plan the packaged edges give, and one line per crate whose edges differ from `plan`'s.
pub(crate) fn compare(
    plan: &Plan,
    edges: &BTreeMap<String, BTreeSet<String>>,
) -> Result<(Plan, Vec<String>), PlanError> {
    let list = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join(", ");
    let differences = plan
        .order
        .iter()
        .filter_map(|c| {
            let packaged = edges.get(&c.name).cloned().unwrap_or_default();
            (packaged != c.depends_on).then(|| {
                format!(
                    "{}: the plan has [{}], the packaged manifest has [{}]",
                    c.name,
                    list(&c.depends_on),
                    list(&packaged)
                )
            })
        })
        .collect();
    Ok((plan.with_edges(edges)?, differences))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::PlannedCrate;

    #[test]
    fn every_kind_target_and_rename_is_an_edge_and_outsiders_are_not() {
        let manifest = r#"
[dependencies.a]
version = "1"
[dependencies.alias]
package = "b"
version = "1"
[dependencies.serde]
version = "1"
[build-dependencies.c]
version = "1"
[target."cfg(unix)".dev-dependencies.d]
version = "1"
[dev-dependencies.me]
version = "1"
"#;
        let names = ["a", "b", "c", "d", "me"].into_iter().collect();
        let found: Vec<_> = edges_in(manifest, "me", &names)
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(found, ["a", "b", "c", "d"]);
    }

    fn crate_(name: &str, deps: &[&str]) -> PlannedCrate {
        PlannedCrate {
            name: name.into(),
            version: "1.0.0".parse().unwrap(),
            depends_on: deps.iter().map(|d| (*d).to_owned()).collect(),
        }
    }

    #[test]
    fn a_disagreement_is_reported_and_the_packaged_edges_decide_the_order() {
        let plan = Plan {
            order: vec![crate_("a", &[]), crate_("b", &[])],
        };
        // Control: the same edges give the same plan and nothing to report.
        let same = BTreeMap::new();
        assert_eq!(compare(&plan, &same).unwrap(), (plan.clone(), vec![]));
        let edges = BTreeMap::from([("a".to_owned(), BTreeSet::from(["b".to_owned()]))]);
        let (exact, differences) = compare(&plan, &edges).unwrap();
        assert_eq!(exact.fingerprint(), "b@1.0.0;a@1.0.0");
        assert_eq!(
            differences,
            ["a: the plan has [], the packaged manifest has [b]"]
        );
    }
}
