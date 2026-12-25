//! `modset.toml` as it's written, where requirements have short names.

use crate::choice::Choices;
use crate::manifest::{Game, Manifest, Program};
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::settings::Asked;
use crate::tag::Tag;
use crate::takes::{Input, Takes};
use crate::version::Version;
use crate::written_requires::Required;
use crate::written_settings::{self, WrittenSettingsFile};
use crate::written_variant::{self, WrittenVariant};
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
    #[serde(default)]
    tags: Vec<Tag>,
    game: Option<Game>,
    /// Any name → the package. The names mean nothing outside this file.
    #[serde(default)]
    requires: BTreeMap<String, Required>,
    /// The folder that it has to be put in.
    #[serde(rename = "in")]
    place: Option<Input>,
    tool: Option<RelPath>,
    /// What the tool takes, by the names that mods give it with.
    args: Option<BTreeMap<String, Input>>,
    with: Option<BTreeMap<String, Input>>,
    /// By build of the game.
    #[serde(default)]
    platform: BTreeMap<Platform, WrittenVariant>,
    /// Any name → a settings file. Other packages use the name too.
    #[serde(default)]
    settings: BTreeMap<String, WrittenSettingsFile>,
    /// By a name from `requires`, `game` or `self`, then the name of one of its settings files.
    #[serde(default)]
    values: BTreeMap<String, Asked>,
    #[serde(default, rename = "override")]
    overrides: Choices,
}

impl TryFrom<Written> for Manifest {
    type Error = anyhow::Error;
    fn try_from(mut written: Written) -> Result<Self> {
        if written.platform.is_empty() {
            // It only has settings or requirements, which are for every build.
            written
                .platform
                .insert(Platform::Any, WrittenVariant::default());
        }
        let values = written.values.remove(SELF).unwrap_or_default();
        let game_values = written.values.remove(GAME).unwrap_or_default();
        if written.game.is_none() && !game_values.is_empty() {
            bail!("values.{GAME} needs game =");
        }
        if written.game.is_some() && written.place.is_some() {
            bail!("a mod for one game knows its folders, so leave out either game or [in]");
        }
        let tool = tool(written.tool, written.args, written.with)?;
        let Requires {
            ids: requires,
            places,
            versions,
        } = requires(written.requires);
        let mut platforms = BTreeMap::new();
        for (build, variant) in written.platform {
            platforms.insert(build, written_variant::read(variant, &requires)?);
        }
        let settings = written_settings::read(written.settings, &requires)?;
        Ok(Self {
            description: written.description,
            tags: written.tags,
            game: written.game,
            requires: by_package(requires, written.values)?,
            places,
            versions,
            place: written.place,
            tool,
            platforms,
            overrides: written.overrides,
            settings,
            values,
            game_values,
        })
    }
}

/// A tool has to say what it takes, even if that's nothing, so that people can see how to use it.
fn tool(
    path: Option<RelPath>,
    args: Option<BTreeMap<String, Input>>,
    with: Option<BTreeMap<String, Input>>,
) -> Result<Option<Program>> {
    match (path, args, with) {
        (None, None, None) => Ok(None),
        (None, _, _) => bail!("args and with say what a tool takes, so they need tool ="),
        (Some(_), None, None) => bail!("a tool has to say what it takes, in args or with"),
        (Some(path), args, with) => {
            let takes = Takes {
                args: args.unwrap_or_default(),
                with: with.unwrap_or_default(),
            };
            Ok(Some(Program { path, takes }))
        }
    }
}

/// What it calls each required package, and what it says about some.
pub struct Requires {
    pub ids: BTreeMap<String, PackageId>,
    pub places: BTreeMap<PackageId, RelPath>,
    pub versions: BTreeMap<PackageId, Version>,
}

pub fn requires(written: BTreeMap<String, Required>) -> Requires {
    let place = |r: &Required| Some((r.id.clone(), r.place.clone()?));
    let version = |r: &Required| Some((r.id.clone(), r.version.clone()?));
    Requires {
        places: written.values().filter_map(place).collect(),
        versions: written.values().filter_map(version).collect(),
        ids: written.into_iter().map(|(name, r)| (name, r.id)).collect(),
    }
}

/// Each required package, with the values to set in its files.
pub fn by_package(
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
        Ok(())
    }

    #[test]
    fn refuses_unclear_names() {
        for bad in [
            "values.x.config.k = 1",
            "settings.x = { path = 'a.ini', tool = 't' }",
            "settings.x.path = 'a.ini'",
            "requires.game = 'github:t/a'",
            "requires.self = 'github:t/a'",
            "requires = { x = 'github:t/a', y = 'github:T/A' }",
            "requires.x = 'a'",
            "requires.x = { mod = 'github:t/a', in = '../a' }",
            "requires.x = { mod = 'github:t/a', on = 'a' }",
            "requires.x = { mod = 'https://a.b/c.zip', at = 'a' }",
            "requires.x = { in = 'a' }",
            "requires.x = { mod = 'git+https://a.b/c', at = 'v1' }",
            "game.steam = 1",
            "game = './other.toml'",
            "values.game.config.k = 1",
            "tags = ['Big Mods']",
            "args.a = { description = '', example = 1 }",
            "tool = 'a.wasm'\nargs.a = 1",
            "tool = 'a.wasm'",
            "game = 'github:t/g'\nin = { description = '', example = '' }",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
        for good in [
            "[requires]",
            "requires.x = { mod = 'github:t/a' }",
            "requires.x = { mod = 'github:t/a', at = 'v1' }",
            "in = { description = 'x', example = 'y' }\nrequires.x = { mod = 'github:t/a', in = 'a/b' }",
            "tags = ['loader', 'steam-input']",
            "tool = 'a.wasm'\nargs.'*' = { description = '', example.a.b = 1 }",
            "tool = 'a.wasm'\nargs = {}",
            "[requires]\n[override]\n'github:t/a'.external = true",
            "game = './game.toml'\nvalues.game.config.k = 1",
            "game = 'github:t/g'\nrequires.x = 'github:t/a'\nvalues.x.config.k = 1",
            "requires.t = 'github:t/a'\nsettings.x = { path = 'a.ini', tool = 't' }",
        ] {
            assert!(read(good).is_ok(), "{good}");
        }
    }
}
