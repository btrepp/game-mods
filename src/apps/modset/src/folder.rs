//! A package in a local folder: its `modset.toml` next to its files.

use crate::manifest::{Manifest, Origin, Package};
use crate::package_id::PackageId;
use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::Path;

const MANIFEST: &str = "modset.toml";

pub fn package(folder: &Path, id: &PackageId) -> Result<Package> {
    let file = folder.join(MANIFEST);
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let manifest: Manifest =
        toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
    if manifest.package.name != *id {
        bail!("{} is {}, not {id}", file.display(), manifest.package.name);
    }
    Ok(Package {
        origin: Origin::Local(folder.to_owned()),
        manifest,
    })
}

/// Each wanted file's path in the game folder, and its contents.
pub fn pick(folder: &Path, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<(RelPath, Vec<u8>)>> {
    let mut picked = Vec::new();
    for (from, to) in files {
        for path in files_under(folder, from)? {
            let dest = relocate(&path, from, to).filter(|dest| !dest.as_str().is_empty());
            let Some(dest) = dest else {
                bail!("{from} is a file, so it needs a file name in the game folder");
            };
            picked.push((dest, std::fs::read(folder.join(path.as_str()))?));
        }
    }
    Ok(picked)
}

/// `path` itself if it's a file, else every file in it, except the manifest.
fn files_under(folder: &Path, path: &RelPath) -> Result<Vec<RelPath>> {
    let (mut files, mut todo) = (Vec::new(), vec![path.clone()]);
    while let Some(path) = todo.pop() {
        let full = folder.join(path.as_str());
        if !full
            .metadata()
            .with_context(|| format!("{path} isn't in {}", folder.display()))?
            .is_dir()
        {
            files.push(path);
            continue;
        }
        for entry in full.read_dir()? {
            let name = entry?
                .file_name()
                .into_string()
                .ok()
                .context("file name isn't text")?;
            let child = if path.as_str().is_empty() {
                name
            } else {
                format!("{path}/{name}")
            };
            todo.push(RelPath::try_from(child)?);
        }
    }
    files.retain(|file| file.as_str() != MANIFEST);
    Ok(files)
}
