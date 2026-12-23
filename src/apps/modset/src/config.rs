//! The player's files: `config.toml`, and `games/<name>.toml` for each game they mod.

use crate::game_id::GameId;
use crate::index::Location;
use crate::package_id::PackageId;
use crate::settings::Settings;
use anyhow::{Context, Result, bail};
use semver::VersionReq;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `config.toml`, which is optional.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default)]
    pub index: Location,
}

/// One game's list of mods: the desired state of its folder.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    #[serde(default)]
    pub game: GameOptions,
    #[serde(default)]
    pub dependencies: BTreeMap<PackageId, Listed>,
    /// Folders to use instead of packages from the index, for developing mods.
    #[serde(default)]
    pub patch: BTreeMap<PackageId, Folder>,
    /// Values to keep set in ini-style files.
    #[serde(default)]
    pub settings: Settings,
}

/// `[game]`, for when the usual isn't right.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameOptions {
    /// Where the game is, if it's not from a store the index knows. Like `Folder::path`.
    pub path: Option<PathBuf>,
    /// The Steam launch option, instead of what the mods ask for.
    pub launch: Option<String>,
}

/// `"0.1"`, or `{ version = "0.1", enabled = false }`.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Listed {
    Version(VersionReq),
    Detailed(Detailed),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detailed {
    version: VersionReq,
    #[serde(default = "on")]
    enabled: bool,
}

fn on() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    /// Relative ones are relative to the file they're in; absolute once loaded.
    pub path: PathBuf,
}

pub fn options(dir: &Path) -> Result<Options> {
    let file = dir.join("config.toml");
    if file.exists() {
        read(&file)
    } else {
        Ok(Options::default())
    }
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
    let mut list: ModList = read(&file)?;
    let base = file.parent().unwrap_or(Path::new("/"));
    let patches = list.patch.values_mut().map(|patch| &mut patch.path);
    for path in patches.chain(&mut list.game.path) {
        *path = base.join(&path);
    }
    Ok(list)
}

fn read<T: DeserializeOwned>(file: &Path) -> Result<T> {
    let text =
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    toml::from_str(&text).with_context(|| format!("in {}", file.display()))
}

/// The mods that are on, and the versions of each that will do.
pub fn enabled(list: &ModList) -> BTreeMap<PackageId, VersionReq> {
    let version = |listed: &Listed| match listed {
        Listed::Version(version) => Some(version.clone()),
        Listed::Detailed(d) => d.enabled.then(|| d.version.clone()),
    };
    list.dependencies
        .iter()
        .filter_map(|(id, listed)| Some((id.clone(), version(listed)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mod_list() -> Result<()> {
        let list: ModList = toml::from_str(
            r#"
            [game]
            path = "/games/st"
            [dependencies]
            "a/on" = "0.1"
            "a/also-on" = { version = "1" }
            "a/off" = { version = "1", enabled = false }
            [settings."a.cfg".Section]
            on = true
            [patch]
            "a/on" = { path = "dev" }
            "#,
        )?;
        let on: Vec<String> = enabled(&list).keys().map(ToString::to_string).collect();
        assert_eq!(on, ["a/also-on", "a/on"]);
        assert!(
            toml::from_str::<ModList>(
                "[dependencies]\n\"a/b\" = { version = \"1\", enable = false }"
            )
            .is_err()
        );
        Ok(())
    }
}
