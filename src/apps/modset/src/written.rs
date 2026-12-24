//! `modset.toml` as it's written, where requirements have short names.

use crate::choice::Choices;
use crate::manifest::{Game, Manifest, Variant};
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::settings::{Asked, SettingsFile};
use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;

/// What a package calls itself, and its game.
const SELF: &str = "self";
const GAME: &str = "game";

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Written {
    description: String,
    game: Option<Game>,
    /// Any name → the package. The names mean nothing outside this file.
    #[serde(default)]
    requires: BTreeMap<String, PackageId>,
    /// By build of the game.
    #[serde(default)]
    platform: BTreeMap<Platform, Variant>,
    /// Any name → a settings file. Other packages use the name too.
    #[serde(default)]
    settings: BTreeMap<String, SettingsFile>,
    /// By a name from `requires`, `game` or `self`, then the name of one of its settings files.
    #[serde(default)]
    values: BTreeMap<String, Asked>,
    #[serde(default, rename = "override")]
    overrides: Choices,
}

impl TryFrom<Written> for Manifest {
    type Error = anyhow::Error;
    fn try_from(mut written: Written) -> Result<Self> {
        if matches!(written.game, Some(Game::Is(_))) {
            check_game(&written)?;
        } else if written.platform.is_empty() {
            // It only has settings or requirements, which are for every build.
            written.platform.insert(Platform::Any, Variant::default());
        }
        let values = written.values.remove(SELF).unwrap_or_default();
        let game_values = written.values.remove(GAME).unwrap_or_default();
        if written.game.is_none() && !game_values.is_empty() {
            bail!("values.{GAME} needs game = and the address of the game's package");
        }
        Ok(Self {
            description: written.description,
            game: written.game,
            requires: by_package(written.requires, written.values)?,
            platforms: written.platform,
            overrides: written.overrides,
            settings: written.settings,
            values,
            game_values,
        })
    }
}

/// A game's package only says things about it, so that mods needn't.
fn check_game(written: &Written) -> Result<()> {
    let only_game = written.platform.is_empty()
        && written.requires.is_empty()
        && written.values.is_empty()
        && written.overrides.is_empty();
    if !only_game {
        bail!(
            "a package with [game] only describes the game; in a mod, put game = and that package's name"
        );
    }
    Ok(())
}

/// Each required package, with the values to set in its files.
fn by_package(
    requires: BTreeMap<String, PackageId>,
    mut values: BTreeMap<String, Asked>,
) -> Result<BTreeMap<PackageId, Asked>> {
    let mut packages = BTreeMap::new();
    for (name, id) in requires {
        if name == SELF || name == GAME {
            bail!("requires can't call a package {name:?}, which already means something");
        }
        let overrides = values.remove(&name).unwrap_or_default();
        if packages.insert(id.clone(), overrides).is_some() {
            bail!("requires has {id} twice");
        }
    }
    match values.keys().next() {
        Some(name) => bail!("values.{name}: {name:?} isn't in requires, {GAME:?} or {SELF:?}"),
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
    fn values_go_to_the_package_with_that_name() -> Result<()> {
        let manifest = read(
            "game = 'github:t/game'
             requires = { x = 'github:t/loader', y = 'github:t/plain' }
             values = { self.own.k = 1, x.config.S.k = 2, game.engine.k = 3 }",
        )?;
        let keys = |id: &str| -> Result<Vec<String>> {
            let values = manifest.requires.get(&id.to_owned().try_into()?);
            Ok(values.into_iter().flat_map(|s| s.keys().cloned()).collect())
        };
        assert_eq!(keys("github:t/loader")?, ["config"]);
        assert!(keys("github:t/plain")?.is_empty());
        assert_eq!(manifest.requires.len(), 2);
        assert!(manifest.values.keys().eq(["own"]));
        assert!(manifest.game_values.keys().eq(["engine"]));
        Ok(())
    }

    #[test]
    fn a_mod_without_platforms_is_for_any() -> Result<()> {
        let platforms = |text| -> Result<Vec<Platform>> {
            let manifest: Manifest = toml::from_str(text)?;
            Ok(manifest.platforms.into_keys().collect())
        };
        assert_eq!(platforms("description = ''")?, [Platform::Any]);
        assert!(platforms("description = ''\ngame.steam = 1")?.is_empty());
        Ok(())
    }

    #[test]
    fn refuses_unclear_names() {
        for bad in [
            "values.x.config.k = 1",
            "values.game.config.k = 1",
            "settings.x = { path = 'a.yaml', format = 'yaml' }",
            "settings.x.path = 'a.ini'",
            "requires.game = 'github:t/a'",
            "requires.self = 'github:t/a'",
            "requires = { x = 'github:t/a', y = 'github:T/A' }",
            "requires.x = 'a'",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
        assert!(toml::from_str::<Manifest>("description = ''\ngame.steam = 1").is_ok());
        assert!(
            read("platform.any = {}\ngame.steam = 1").is_err(),
            "a mod that's a game"
        );
        for good in [
            "[requires]",
            "[requires]\n[override]\n'github:t/a'.external = true",
            "game = 'github:t/g'\nrequires.x = 'github:t/a'\nvalues.x.config.k = 1",
            "settings.x = { path = 'a.ini', format = 'ini' }",
        ] {
            assert!(read(good).is_ok(), "{good}");
        }
    }
}
