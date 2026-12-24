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
use std::path::{Path, PathBuf};

/// One game's list of mods: the desired state of its folder.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    /// For a game that no mod says, or that they get wrong here.
    #[serde(default)]
    pub game: GameChoice,
    /// The set to use, on top of the mods here: any package, but usually one of the player's.
    #[serde(default, deserialize_with = "listed_set")]
    pub set: Option<PackageId>,
    #[serde(default)]
    pub launch: LaunchChoice,
    #[serde(default)]
    pub mods: Choices,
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

/// Every game with a list.
pub fn games(dir: &Path) -> Result<Vec<ListName>> {
    let dir = dir.join("games");
    let entries = dir
        .read_dir()
        .with_context(|| format!("no mod lists: reading {}", dir.display()))?;
    let mut games = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "toml") {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            games.push(ListName::try_from(name).with_context(|| path.display().to_string())?);
        }
    }
    if games.is_empty() {
        bail!("no mod lists in {}", dir.display());
    }
    games.sort();
    Ok(games)
}

pub fn list(dir: &Path, game: &ListName) -> Result<ModList> {
    let (mut list, base) = read::<ModList>(&list_file(dir, game))?;
    choice::anchor(&mut list.mods, list.game.place.as_mut(), &base);
    Ok(list)
}

/// One of the player's sets: a package like any other, in a file here.
pub fn set(dir: &Path, name: &ListName) -> Result<Package> {
    let (manifest, base) = read(&dir.join("sets").join(format!("{name}.toml")))?;
    let origin = Origin::Local(base);
    Ok(Package { origin, manifest })
}

/// Every set the player has.
pub fn sets(dir: &Path) -> Vec<String> {
    let entries = dir.join("sets").read_dir().into_iter().flatten().flatten();
    let files = entries
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"));
    let mut names: Vec<String> = files
        .filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

/// A set as the player writes it: one of their own needs only its name.
pub fn set_id(text: String) -> Result<PackageId> {
    if text.contains(':') {
        text.try_into()
    } else {
        Ok(PackageId::Set(text.try_into()?))
    }
}

fn listed_set<'de, D: Deserializer<'de>>(from: D) -> Result<Option<PackageId>, D::Error> {
    set_id(String::deserialize(from)?)
        .map(Some)
        .map_err(D::Error::custom)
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

/// The mods that are on, and the set.
pub fn enabled(list: &ModList) -> impl Iterator<Item = &PackageId> {
    let mods = list
        .mods
        .iter()
        .filter(|(_, choice)| choice.enabled)
        .map(|(id, _)| id);
    mods.chain(&list.set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let list: ModList = toml::from_str(
            r#"
            game.path = "/games/one"
            set = "couch"
            launch.command = "mangohud %command%"
            [mods]
            "github:a/on" = { path = "dev" }
            "github:a/repo#off" = false
            "https://example.com/on.zip" = true
            [mods."github:a/set".settings.Section]
            on = true
            "#,
        )?;
        let on: Vec<String> = enabled(&list).map(ToString::to_string).collect();
        assert_eq!(
            on,
            [
                "github:a/on",
                "github:a/set",
                "https://example.com/on.zip",
                "set:couch"
            ]
        );
        Ok(())
    }
}
