//! A set of packages plus everything they require.

use crate::package_id::PackageId;
use crate::recipe::Package;
use anyhow::{Context, Result};
use std::collections::BTreeMap;

/// Every package reachable from `roots`, once each. Loops are fine: order doesn't matter,
/// because packages never overwrite each other's files.
pub fn closure<'a>(
    roots: impl Iterator<Item = &'a PackageId>,
    package: impl Fn(&PackageId) -> Result<Package>,
) -> Result<Vec<Package>> {
    let mut found: BTreeMap<PackageId, Package> = BTreeMap::new();
    let mut todo: Vec<(PackageId, String)> = roots
        .map(|id| (id.clone(), "your list".to_owned()))
        .collect();
    while let Some((id, wanted_by)) = todo.pop() {
        if found.contains_key(&id) {
            continue;
        }
        let p = package(&id).with_context(|| format!("package {id}, required by {wanted_by}"))?;
        todo.extend(
            p.recipe
                .requires
                .iter()
                .map(|dep| (dep.clone(), id.to_string())),
        );
        found.insert(id, p);
    }
    Ok(found.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(id: &PackageId) -> Result<Package> {
        let requires = match id.to_string().as_str() {
            "t/song" => r#"["t/menu", "t/loader"]"#,
            "t/menu" => r#"["t/loader"]"#,
            "t/loader" => "[]",
            "t/ping" => r#"["t/pong"]"#,
            "t/pong" => r#"["t/ping"]"#,
            other => anyhow::bail!("no {other}"),
        };
        let recipe = toml::from_str(&format!("version='1'\ndescription=''\nrequires={requires}"))?;
        Ok(Package {
            id: id.clone(),
            local: None,
            recipe,
        })
    }

    fn names(root: &str) -> Result<Vec<String>> {
        let root = PackageId::try_from(root.to_owned())?;
        Ok(closure([&root].into_iter(), fake)?
            .iter()
            .map(|p| p.id.to_string())
            .collect())
    }

    #[test]
    fn follows_mods_that_need_mods_once() -> Result<()> {
        assert_eq!(names("t/song")?, ["t/loader", "t/menu", "t/song"]);
        assert_eq!(names("t/ping")?, ["t/ping", "t/pong"]);
        assert!(names("t/missing").is_err());
        Ok(())
    }
}
