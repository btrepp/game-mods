//! The player's files: `sets/<name>.toml` for each set of mods, with a `<name>.lock` next to it.

use crate::choice;
use crate::manifest::{Manifest, Origin, Package};
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn lock_file(dir: &Path, set: &SetName) -> PathBuf {
    dir.join("sets").join(format!("{set}.lock"))
}

pub fn set_file(dir: &Path, set: &SetName) -> PathBuf {
    dir.join("sets").join(format!("{set}.toml"))
}

/// Every set the player has.
pub fn sets(dir: &Path) -> Result<Vec<SetName>> {
    let dir = dir.join("sets");
    let entries = match dir.read_dir() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        read => read.with_context(|| format!("reading {}", dir.display()))?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "toml") {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            names.push(SetName::try_from(name).with_context(|| path.display().to_string())?);
        }
    }
    names.sort();
    Ok(names)
}

/// One of the player's sets: a package like any other, in a file here.
pub fn set(dir: &Path, name: &SetName) -> Result<Package> {
    let file = std::path::absolute(set_file(dir, name))?;
    if !file.exists() {
        bail!("you have no set {name}; `modset add {name} MOD` starts one");
    }
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let mut manifest: Manifest =
        toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
    let base = file.parent().unwrap_or(Path::new("/")).to_owned();
    choice::anchor(&mut manifest.overrides, &base);
    let origin = Origin::Local(base);
    Ok(Package { origin, manifest })
}
