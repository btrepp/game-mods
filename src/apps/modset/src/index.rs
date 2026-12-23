//! The index: a folder of `owner/name.toml` packages and `game/name.toml` games, on the web or on disk.

use crate::config::Overrides;
use crate::dependency::Dependency;
use crate::download;
use crate::folder;
use crate::game_id::GameId;
use crate::package_id::PackageId;
use crate::recipe::{GameRecipe, Package, Recipe};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::PathBuf;

const DEFAULT: &str = "https://raw.githubusercontent.com/btrepp/game-mods/main/index";
const MAX_RECIPE: u64 = 1 << 20;

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "String")]
pub enum Index {
    Web(String),
    Folder(PathBuf),
}

impl Default for Index {
    fn default() -> Self {
        Self::Web(DEFAULT.to_owned())
    }
}

impl TryFrom<String> for Index {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text.starts_with("https://") {
            Ok(Self::Web(text.trim_end_matches('/').to_owned()))
        } else if PathBuf::from(&text).is_absolute() {
            Ok(Self::Folder(text.into()))
        } else {
            bail!("index {text:?} must be an https:// URL or an absolute path")
        }
    }
}

/// The package from its override folder if it has one, else from the index.
pub fn package(index: &Index, overrides: &Overrides, id: &PackageId) -> Result<Package> {
    let local = overrides.get(&Dependency::Package(id.clone())).cloned();
    let recipe = match &local {
        Some(folder) => folder::recipe(folder)?,
        None => recipe(index, id)?,
    };
    Ok(Package {
        id: id.clone(),
        local,
        recipe,
    })
}

pub fn game(index: &Index, id: &GameId) -> Result<GameRecipe> {
    toml::from_str(&read(index, &id.to_string())?).context("bad game file")
}

fn recipe(index: &Index, id: &PackageId) -> Result<Recipe> {
    toml::from_str(&read(index, &id.to_string())?).context("bad recipe")
}

fn read(index: &Index, name: &str) -> Result<String> {
    match index {
        Index::Web(base) => Ok(String::from_utf8(download::get(
            &format!("{base}/{name}.toml"),
            MAX_RECIPE,
        )?)?),
        Index::Folder(dir) => {
            let file = dir.join(format!("{name}.toml"));
            std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))
        }
    }
}
