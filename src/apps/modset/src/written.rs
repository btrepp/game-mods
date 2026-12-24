//! `modset.toml` as it's written, where requirements have short names.

use crate::choice::Choices;
use crate::manifest::{Game, Manifest, Variant};
use crate::package_id::PackageId;
use crate::platform::Platform;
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
    game: Option<Game>,
    /// Any name → the package. The names mean nothing outside this file.
    requires: Option<BTreeMap<String, PackageId>>,
    /// By build of the game. A mod has to say, even if it's `any`, unless it
    /// only requires others.
    #[serde(default)]
    platform: BTreeMap<Platform, Variant>,
    /// By a name from `requires`, or `self`.
    #[serde(default)]
    settings: BTreeMap<String, Settings>,
    #[serde(default, rename = "override")]
    overrides: Choices,
}

impl TryFrom<Written> for Manifest {
    type Error = anyhow::Error;
    fn try_from(mut written: Written) -> Result<Self> {
        if !written.overrides.is_empty() && !is_set(&written) {
            bail!("only a set of mods can have an [override]");
        }
        if matches!(written.game, Some(Game::Is(_))) {
            check_game(&written)?;
        } else if written.platform.is_empty() && !is_set(&written) {
            bail!(
                "it doesn't say which builds of the game it's for: it needs a [platform.any], or ones like [platform.windows-x64]"
            );
        }
        let settings = written.settings.remove(SELF).unwrap_or_default();
        Ok(Self {
            description: written.description,
            game: written.game,
            requires: by_package(written.requires.unwrap_or_default(), written.settings)?,
            by_hand: written.by_hand,
            platforms: written.platform,
            overrides: written.overrides,
            settings_file: written.settings_file,
            settings,
        })
    }
}

/// Whether it's only a set of other mods, with settings for them. It can be empty, but has to
/// have a `[requires]`.
fn is_set(written: &Written) -> bool {
    written.requires.is_some()
        && written.settings_file.is_none()
        && written.by_hand.is_none()
        && !written.settings.contains_key(SELF)
}

/// A game's package only says things about it, so that mods needn't.
fn check_game(written: &Written) -> Result<()> {
    let only_game = written.platform.is_empty()
        && written.requires.is_none()
        && written.settings.is_empty()
        && written.settings_file.is_none()
        && written.by_hand.is_none();
    if !only_game {
        bail!(
            "a package with [game] only describes the game; in a mod, put game = and that package's name"
        );
    }
    Ok(())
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
        Ok(toml::from_str(&format!(
            "description = ''\nplatform.any = {{}}\n{text}"
        ))?)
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
            "settings-file = 'a'\noverride.'github:t/a'.external = true",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
        assert!(
            toml::from_str::<Manifest>("description = ''").is_err(),
            "no platform"
        );
        assert!(read("game.steam = 1").is_err(), "a mod that's a game");
        for good in [
            "game.steam = 1",
            "[requires]",
            "[requires]\n[override]\n'github:t/a'.external = true",
            "game = 'github:t/g'\nrequires.x = 'github:t/a'\nsettings.x.k = 1",
        ] {
            let text = format!("description = ''\n{good}");
            assert!(toml::from_str::<Manifest>(&text).is_ok(), "{good}");
        }
    }
}
