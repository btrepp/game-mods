//! The player's files: `games/<name>.toml` for each game they mod, and `sets/<name>.toml` for
//! mods that a game can switch to.

use crate::choice::{self, Choices};
use crate::game_choice::GameChoice;
use crate::list_name::ListName;
use crate::manifest::{Origin, Package};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// A game's own file: which mods it should have.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    /// For a game that no mod says, or that they get wrong here.
    #[serde(default)]
    pub game: GameChoice,
    /// The set of mods it uses: any package, but usually one of the player's.
    #[serde(deserialize_with = "listed_set")]
    pub set: PackageId,
    #[serde(default)]
    pub launch: LaunchChoice,
    /// Changes to packages, whichever set has them. They don't add any.
    #[serde(default, rename = "override")]
    pub overrides: Choices,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchChoice {
    /// The whole Steam launch option, instead of what the mods ask for.
    pub command: Option<String>,
}

pub fn list_file(dir: &Path, game: &ListName) -> PathBuf {
    dir.join("games").join(format!("{game}.toml"))
}

pub fn lock_file(dir: &Path, game: &ListName) -> PathBuf {
    dir.join("games").join(format!("{game}.lock"))
}

pub fn set_file(dir: &Path, set: &ListName) -> PathBuf {
    dir.join("sets").join(format!("{set}.toml"))
}

/// Every game with a list.
pub fn games(dir: &Path) -> Result<Vec<ListName>> {
    names(&dir.join("games"))
}

/// Every set the player has.
pub fn sets(dir: &Path) -> Result<Vec<ListName>> {
    names(&dir.join("sets"))
}

fn names(dir: &Path) -> Result<Vec<ListName>> {
    let entries = match dir.read_dir() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        read => read.with_context(|| format!("reading {}", dir.display()))?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "toml") {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            names.push(ListName::try_from(name).with_context(|| path.display().to_string())?);
        }
    }
    names.sort();
    Ok(names)
}

pub fn list(dir: &Path, game: &ListName) -> Result<ModList> {
    let file = list_file(dir, game);
    if !file.exists() {
        bail!("you have no game called that; `modset add {game} MOD` starts one");
    }
    let (mut list, base) = read::<ModList>(&file)?;
    choice::anchor(&mut list.overrides, list.game.place.as_mut(), &base);
    Ok(list)
}

/// One of the player's sets: a package like any other, in a file here.
pub fn set(dir: &Path, name: &ListName) -> Result<Package> {
    let (manifest, base) = read(&set_file(dir, name))?;
    let origin = Origin::Local(base);
    Ok(Package { origin, manifest })
}

/// A set as the player writes it: one of their own needs only its name.
pub fn set_id(text: String) -> Result<PackageId> {
    if text.contains(':') {
        text.try_into()
    } else {
        Ok(PackageId::Set(text.try_into()?))
    }
}

fn listed_set<'de, D: Deserializer<'de>>(from: D) -> Result<PackageId, D::Error> {
    set_id(String::deserialize(from)?).map_err(D::Error::custom)
}

/// A file, and the folder that paths in it start from.
fn read<T: DeserializeOwned>(file: &Path) -> Result<(T, PathBuf)> {
    let file = std::path::absolute(file)?;
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let read = toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
    let base = file.parent().unwrap_or(Path::new("/"));
    Ok((read, base.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_games_file() -> Result<()> {
        let list: ModList = toml::from_str(
            r#"
            game.path = "/games/one"
            set = "couch"
            launch.command = "mangohud %command%"
            [override]
            "github:a/on" = { path = "dev" }
            [override."github:a/set".settings.Section]
            on = true
            "#,
        )?;
        assert_eq!(list.set.to_string(), "set:couch");
        assert_eq!(list.overrides.len(), 2);
        let pack: ModList = toml::from_str("set = 'github:a/pack'")?;
        assert_eq!(pack.set.to_string(), "github:a/pack");
        assert!(toml::from_str::<ModList>("set = '../x'").is_err());
        assert!(toml::from_str::<ModList>("").is_err(), "no set");
        Ok(())
    }
}
