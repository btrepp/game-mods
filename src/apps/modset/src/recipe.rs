//! What a package is: data only, nothing in it runs at install time.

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
    /// The one game it's for; absent if it works in several.
    pub app_id: Option<u32>,
    pub tested_build: Option<u32>,
    #[serde(default)]
    pub requires: Vec<PackageId>,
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
