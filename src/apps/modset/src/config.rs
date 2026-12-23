//! The player's files: `games/<name>.toml` for each game they mod.

use crate::game_id::GameId;
use crate::package_id::PackageId;
use crate::patch::{self, GamePlace, Patches};
use crate::settings::Settings;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One game's list of mods: the desired state of its folder.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    /// Which game it is, if no mod says.
    pub game: Option<GamePlace>,
    /// The Steam launch option, instead of what the mods ask for.
    pub launch: Option<String>,
    #[serde(default)]
    pub mods: BTreeMap<PackageId, bool>,
    /// Where to get packages, downloads and the game instead.
    #[serde(default)]
    pub patch: Patches,
    /// Values to keep set in ini-style files.
    #[serde(default)]
    pub settings: Settings,
}

pub fn list_file(dir: &Path, game: &GameId) -> PathBuf {
    dir.join("games").join(format!("{game}.toml"))
}

pub fn lock_file(dir: &Path, game: &GameId) -> PathBuf {
    dir.join("games").join(format!("{game}.lock"))
}

/// Every game with a list.
pub fn games(dir: &Path) -> Result<Vec<GameId>> {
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
            games.push(GameId::try_from(name).with_context(|| path.display().to_string())?);
        }
    }
    if games.is_empty() {
        bail!("no mod lists in {}", dir.display());
    }
    games.sort();
    Ok(games)
}

pub fn list(dir: &Path, game: &GameId) -> Result<ModList> {
    let file = std::path::absolute(list_file(dir, game))?;
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let mut list: ModList =
        toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
    let base = file.parent().unwrap_or(Path::new("/"));
    patch::anchor(&mut list.patch, list.game.as_mut(), base);
    Ok(list)
}

/// The mods that are on.
pub fn enabled(list: &ModList) -> impl Iterator<Item = &PackageId> {
    list.mods.iter().filter(|(_, on)| **on).map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let list: ModList = toml::from_str(
            r#"
            game = "steam:1"
            launch = "mangohud %command%"
            [mods]
            "github:a/on" = true
            "github:a/repo#off" = false
            "https://example.com/on.zip" = true
            [settings."a.cfg".Section]
            on = true
            [patch]
            "github:a/on" = "./dev"
            "steam:1" = "/games/one"
            "#,
        )?;
        let on: Vec<String> = enabled(&list).map(ToString::to_string).collect();
        assert_eq!(on, ["github:a/on", "https://example.com/on.zip"]);
        Ok(())
    }
}
