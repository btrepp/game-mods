//! What a package is: data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::dependency::Dependency;
use crate::digest::Digest;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub version: String,
    pub description: String,
    /// The game build it was tested on; others only get a warning.
    pub tested_steam_build: Option<u32>,
    /// Other packages, and the game (`game/<name>`). A mod loader for many games
    /// doesn't name one: it goes where the mods that require it go.
    #[serde(default)]
    pub requires: Vec<Dependency>,
    /// Files the game itself must have.
    #[serde(default)]
    pub needs: Vec<RelPath>,
    /// Where its files come from. A local package's are in its own folder.
    pub archive: Option<Archive>,
    /// Path in the archive → path in the game folder; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    /// Settings files, written only if missing.
    #[serde(default)]
    pub defaults: BTreeMap<RelPath, String>,
    #[serde(default)]
    pub executable: Vec<RelPath>,
    /// Steam launch option.
    pub launch: Option<String>,
}

/// A game in the index: which stores have it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecipe {
    pub name: String,
    /// Its Steam app ID.
    pub steam: Option<AppId>,
}

/// A zip to download.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    pub url: String,
    pub sha256: Digest,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub id: PackageId,
    /// The folder it's overridden with.
    pub local: Option<PathBuf>,
    pub recipe: Recipe,
}
