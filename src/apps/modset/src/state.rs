//! Which files in a game folder modset put there, kept in the folder itself.

use crate::digest::Digest;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

pub const FILE: &str = ".modset.json";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Owned {
    pub package: PackageId,
    /// Its contents when modset wrote it.
    pub sha256: Digest,
}

pub type OwnedFiles = BTreeMap<RelPath, Owned>;

pub fn load(game: &Path) -> Result<OwnedFiles> {
    match std::fs::read(game.join(FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| format!("{FILE} is damaged")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(OwnedFiles::new()),
        Err(e) => Err(e).with_context(|| format!("reading {FILE}")),
    }
}

pub fn save(game: &Path, owned: &OwnedFiles) -> Result<()> {
    let path = game.join(FILE);
    if owned.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            Ok(()) | Err(_) => Ok(()),
        };
    }
    crate::game_dir::replace(&path, &serde_json::to_vec_pretty(owned)?, false)
}
