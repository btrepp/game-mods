//! Files in a package itself, wherever that came from.

use crate::archive::{self, Picked};
use crate::content::Content;
use crate::folder;
use crate::git_files;
use crate::manifest::{Origin, OwnFiles, Package};
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// The wanted files, given where each goes in the game folder.
pub fn pick(package: &Package, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    match &package.origin {
        _ if files.is_empty() => Ok(Vec::new()),
        Origin::Local(folder) => folder::pick(folder, files),
        Origin::Download { files: own, .. } => match own {
            OwnFiles::Archive(own) => archive::pick(&own.bytes, &own.root, files),
            OwnFiles::Git(folder, commit) => git_files::pick(folder, commit, files),
            OwnFiles::Nowhere => bail!("it's only a modset.toml, so it has no files of its own"),
        },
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
