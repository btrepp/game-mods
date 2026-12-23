//! A package in a local folder: its `modset.toml` next to its files.

use crate::archive::Picked;
use crate::manifest::{self, Manifest, Origin, Package};
use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::Path;

pub fn package(folder: &Path) -> Result<Package> {
    let file = folder.join(manifest::FILE);
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let manifest: Manifest =
        toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
    Ok(Package {
        origin: Origin::Local(folder.to_owned()),
        manifest,
    })
}

pub fn pick(folder: &Path, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    let mut picked = Vec::new();
    for (from, to) in files {
        for path in files_under(folder, from)? {
            let dest = relocate(&path, from, to).filter(|dest| !dest.as_str().is_empty());
            let Some(dest) = dest else {
                bail!("{from} is a file, so it needs a file name in the game folder");
            };
            let file = folder.join(path.as_str());
            picked.push(Picked {
                path: dest,
                bytes: std::fs::read(&file)?,
                executable: is_executable(&file)?,
            });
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
    files.retain(|file| file.as_str() != manifest::FILE);
    Ok(files)
}

#[cfg(unix)]
fn is_executable(file: &Path) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(file.metadata()?.permissions().mode() & 0o100 != 0)
}

#[cfg(not(unix))]
fn is_executable(_: &Path) -> Result<bool> {
    Ok(false)
}
