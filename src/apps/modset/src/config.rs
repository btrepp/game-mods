//! The player's list of mods: the desired state.

use crate::app_id::AppId;
use crate::index::Index;
use crate::package_id::PackageId;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Each mod, on or off.
pub type Mods = BTreeMap<PackageId, bool>;

/// Relative folders are relative to the config file.
pub type Overrides = BTreeMap<PackageId, PathBuf>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub index: Index,
    /// Local folders to use instead of the index, for developing a mod.
    #[serde(default)]
    pub overrides: Overrides,
    /// By Steam app ID.
    pub games: BTreeMap<AppId, Mods>,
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

pub fn enabled(mods: &Mods) -> impl Iterator<Item = &PackageId> {
    mods.iter().filter(|(_, on)| **on).map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let text =
            "[overrides]\n\"a/b\" = \"dev\"\n[games.4452700]\n\"a/b\" = true\n\"a/c\" = false";
        let config: Config = toml::from_str(text)?;
        let mods = config.games.get(&AppId(4452700)).context("no game")?;
        assert_eq!(
            enabled(mods).map(ToString::to_string).collect::<Vec<_>>(),
            ["a/b"]
        );
        assert!(toml::from_str::<Config>("[games.stagetour]").is_err());
        Ok(())
    }
}
