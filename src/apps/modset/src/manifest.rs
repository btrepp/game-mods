//! What a package is (`modset.toml`): data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::digest::Digest;
use crate::lock::Locked;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const FILE: &str = "modset.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Manifest {
    pub description: String,
    /// The game it's for. A mod loader for many games has none.
    pub game: Option<GameRef>,
    /// Other builds only get a warning.
    pub tested_steam_build: Option<u32>,
    #[serde(default)]
    pub requires: Vec<PackageId>,
    /// Files the game itself must have.
    #[serde(default)]
    pub needs: Vec<RelPath>,
    #[serde(default)]
    pub executable: Vec<RelPath>,
    /// Steam launch option.
    pub launch: Option<String>,
    /// Someone else's zip that the files are in, if they're not in the package itself.
    pub source: Option<Source>,
    /// Path in the package → path in the game folder; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    /// Settings files, written only if missing.
    #[serde(default)]
    pub defaults: BTreeMap<RelPath, String>,
}

/// `{ steam = 4452700 }`. Players with it from another store give its folder themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRef {
    pub steam: AppId,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub sha256: Digest,
}

#[derive(Clone, Debug)]
pub enum Origin {
    /// `root` is the folder in the zip that has the manifest.
    Download {
        locked: Locked,
        root: RelPath,
        zip: Vec<u8>,
    },
    /// The folder it's patched with.
    Local(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
}
