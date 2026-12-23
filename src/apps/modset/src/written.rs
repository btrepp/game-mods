//! `modset.toml` as it's written, where requirements have short names.

use crate::manifest::{Launch, Manifest, Source, Target};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::settings::Settings;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;

/// What a package calls itself.
const SELF: &str = "self";

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Written {
    description: String,
    settings_file: Option<RelPath>,
    by_hand: Option<String>,
    #[serde(default)]
    target: Target,
    /// Any name → the package. The names mean nothing outside this file.
    #[serde(default)]
    requires: BTreeMap<String, PackageId>,
    source: Option<Source>,
    #[serde(default)]
    files: BTreeMap<RelPath, RelPath>,
    #[serde(default)]
    launch: Launch,
    /// By a name from `requires`, or `self`.
    #[serde(default)]
    settings: BTreeMap<String, Settings>,
}

impl TryFrom<Written> for Manifest {
    type Error = anyhow::Error;
    fn try_from(mut written: Written) -> Result<Self> {
        let settings = written.settings.remove(SELF).unwrap_or_default();
        Ok(Self {
            description: written.description,
            target: written.target,
            requires: by_package(written.requires, written.settings)?,
            launch: written.launch,
            by_hand: written.by_hand,
            source: written.source,
            files: written.files,
            settings_file: written.settings_file,
            settings,
        })
    }
}

/// Each required package, with the settings to override in it.
fn by_package(
    requires: BTreeMap<String, PackageId>,
    mut settings: BTreeMap<String, Settings>,
) -> Result<BTreeMap<PackageId, Settings>> {
    let mut packages = BTreeMap::new();
    for (name, id) in requires {
        if name == SELF {
            bail!("requires can't call a package {SELF:?}, which means this one");
        }
        let overrides = settings.remove(&name).unwrap_or_default();
        if packages.insert(id.clone(), overrides).is_some() {
            bail!("requires has {id} twice");
        }
    }
    match settings.keys().next() {
        Some(name) => bail!("settings.{name}: {name:?} isn't in requires, or {SELF:?}"),
        None => Ok(packages),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Manifest> {
        Ok(toml::from_str(&format!("description = ''\n{text}"))?)
    }

    #[test]
    fn settings_go_to_the_package_with_that_name() -> Result<()> {
        let manifest = read(
            "requires = { x = 'github:t/loader', y = 'github:t/plain' }
             settings = { self.own = 1, x.S.k = 2 }",
        )?;
        let keys = |id: &str| -> Result<Vec<String>> {
            let settings = manifest.requires.get(&id.to_owned().try_into()?);
            Ok(settings
                .into_iter()
                .flat_map(|s| s.keys().cloned())
                .collect())
        };
        assert_eq!(keys("github:t/loader")?, ["S"]);
        assert!(keys("github:t/plain")?.is_empty());
        assert_eq!(manifest.requires.len(), 2);
        assert!(manifest.settings.keys().eq(["own"]));
        Ok(())
    }

    #[test]
    fn refuses_unclear_names() {
        for bad in [
            "settings.x.k = 1",
            "requires.self = 'github:t/a'",
            "requires = { x = 'github:t/a', y = 'github:T/A' }",
            "requires.x = 'a'",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }
}
