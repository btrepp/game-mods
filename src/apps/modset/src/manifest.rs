//! What a package is (`modset.toml`): data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::digest::Digest;
use crate::game_id::GameId;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use semver::{Version, VersionReq};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub package: About,
    #[serde(default)]
    pub dependencies: BTreeMap<PackageId, VersionReq>,
    #[serde(default)]
    pub install: Install,
    /// Path in the package → path in the game folder; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    /// Settings files, written only if missing.
    #[serde(default)]
    pub defaults: BTreeMap<RelPath, String>,
    /// Where its files come from. A local package's are in its own folder.
    pub source: Option<Source>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct About {
    pub name: PackageId,
    pub version: Version,
    pub description: String,
    /// The game it's for. A mod loader for many games has none.
    pub game: Option<GameId>,
    /// Other builds only get a warning.
    pub tested_steam_build: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Install {
    /// Files the game itself must have.
    #[serde(default)]
    pub needs: Vec<RelPath>,
    #[serde(default)]
    pub executable: Vec<RelPath>,
    /// Steam launch option.
    pub launch: Option<String>,
}

/// A zip to download.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub sha256: Digest,
    /// The folder in the zip that the package is in.
    pub root: Option<RelPath>,
}

/// A game in the index: which stores have it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameManifest {
    pub name: String,
    /// Its Steam app ID.
    pub steam: Option<AppId>,
}

#[derive(Clone, Debug)]
pub enum Origin {
    /// Checksum of its file in the index, which has its download's checksum in turn.
    Index(Digest),
    /// The folder it's patched with.
    Local(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
}
