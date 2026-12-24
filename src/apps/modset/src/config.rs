//! The player's files: `games/<name>.toml` for each game they mod, and `sets/<name>.toml` for
//! mods that a game can switch to.

use crate::choice::{self, Choices};
use crate::game_choice::GameChoice;
use crate::list_name::ListName;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};

/// One game's list of mods: the desired state of its folder.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    /// For a game that no mod says, or that they get wrong here.
    #[serde(default)]
    pub game: GameChoice,
    /// The set to use. What the game's own list says comes first.
    pub set: Option<ListName>,
    #[serde(default)]
    pub launch: LaunchChoice,
    #[serde(default)]
    pub mods: Choices,
}

/// Mods to turn on together.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModSet {
    #[serde(default)]
    launch: LaunchChoice,
    #[serde(default)]
    mods: Choices,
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
    match &list.set {
        None => Ok(list),
        Some(name) => {
            let file = dir.join("sets").join(format!("{name}.toml"));
            let (mut set, base) = read::<ModSet>(&file)?;
            choice::anchor(&mut set.mods, None, &base);
            Ok(with_set(list, set))
        }
    }
}

fn with_set(list: ModList, set: ModSet) -> ModList {
    let mut mods = set.mods;
    mods.extend(list.mods);
    let command = list.launch.command.or(set.launch.command);
    ModList {
        mods,
        launch: LaunchChoice { command },
        ..list
    }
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

/// The mods that are on.
pub fn enabled(list: &ModList) -> impl Iterator<Item = &PackageId> {
    list.mods
        .iter()
        .filter(|(_, choice)| choice.enabled)
        .map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let list: ModList = toml::from_str(
            r#"
            game = { path = "/games/one" }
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
            ["github:a/on", "github:a/set", "https://example.com/on.zip"]
        );
        Ok(())
    }

    #[test]
    fn a_games_own_list_comes_before_its_set() -> Result<()> {
        let list: ModList = toml::from_str(
            "set = 'vr'\nlaunch.command = 'mine'\nmods = { 'github:a/x' = false, 'github:a/y' = true }",
        )?;
        let set: ModSet = toml::from_str(
            "launch.command = 'its'\nmods = { 'github:a/x' = true, 'github:a/z' = true }",
        )?;
        let list = with_set(list, set);
        let on: Vec<String> = enabled(&list).map(ToString::to_string).collect();
        assert_eq!(on, ["github:a/y", "github:a/z"]);
        assert_eq!(list.launch.command.as_deref(), Some("mine"));
        assert!(toml::from_str::<ModList>("set = '../x'").is_err());
        Ok(())
    }
}
