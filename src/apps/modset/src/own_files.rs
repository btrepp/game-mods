//! Files in a package itself, wherever that came from.

use crate::archive::Picked;
use crate::content::Content;
use crate::folder;
use crate::git_files;
use crate::manifest::{Origin, Package};
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// The wanted files, given where each goes in the game folder.
pub fn pick(package: &Package, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    match &package.origin {
        _ if files.is_empty() => Ok(Vec::new()),
        Origin::Local(folder) => folder::pick(folder, files),
        Origin::Git { folder, locked } => git_files::pick(folder, &locked.commit, files),
    }
}

/// One that isn't installed, but used while installing.
pub fn one(package: &Package, path: &RelPath) -> Result<Content> {
    let same = BTreeMap::from([(path.clone(), path.clone())]);
    let mut picked = pick(package, &same)?.into_iter();
    match picked.next() {
        Some(file) if file.path == *path => Ok(file.content),
        Some(_) => bail!("{path} is a folder, and it should be a file"),
        None => None.with_context(|| format!("{path} isn't in the package")),
    }
}
