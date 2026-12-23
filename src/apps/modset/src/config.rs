//! The player's list of mods: the desired state.

use crate::dependency::Dependency;
use crate::index::Index;
use crate::package_id::PackageId;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Each mod, on or off.
pub type Mods = BTreeMap<PackageId, bool>;

/// Relative folders are relative to the config file.
pub type Overrides = BTreeMap<Dependency, PathBuf>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub index: Index,
    /// Folders to use instead of what the index says: a mod being developed, or a game
    /// from another store.
    #[serde(default)]
    pub overrides: Overrides,
    pub mods: Mods,
}

pub fn load(path: &Path) -> Result<Config> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut config: Config =
        toml::from_str(&text).with_context(|| format!("in {}", path.display()))?;
    let base = std::path::absolute(path)?;
    let base = base.parent().unwrap_or(Path::new("/"));
    for folder in config.overrides.values_mut() {
        *folder = base.join(&folder);
    }
    Ok(config)
}

pub fn enabled(mods: &Mods) -> impl Iterator<Item = &PackageId> + Clone {
    mods.iter().filter(|(_, on)| **on).map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let text = "[overrides]\n\"a/b\" = \"dev\"\n[mods]\n\"a/b\" = true\n\"a/c\" = false";
        let config: Config = toml::from_str(text)?;
        let on: Vec<String> = enabled(&config.mods).map(ToString::to_string).collect();
        assert_eq!(on, ["a/b"]);
        assert!(toml::from_str::<Config>("[mods]\n\"game/x\" = true").is_err());
        Ok(())
    }
}
