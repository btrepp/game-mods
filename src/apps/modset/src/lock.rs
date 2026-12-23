//! `<game>.lock`, next to the game's list: the exact packages last picked.

use crate::digest::Digest;
use crate::manifest::Origin;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use anyhow::{Context, Result};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::Path;

const HEADER: &str = "# Written by modset. Run `modset update` to pick newer versions.\n\n";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Lock {
    #[serde(default, rename = "package")]
    pub packages: Vec<Locked>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Locked {
    pub name: PackageId,
    pub version: Version,
    /// Of the package's file in the index.
    pub checksum: Digest,
}

pub fn load(path: &Path) -> Result<Lock> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("in {}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Lock::default()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

pub fn save(path: &Path, lock: &Lock) -> Result<()> {
    let text = format!("{HEADER}{}", toml::to_string(lock)?);
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

/// Patched packages aren't locked: they're whatever is in their folder.
pub fn of(packages: &Packages) -> Lock {
    let locked = packages
        .iter()
        .filter_map(|(name, package)| match &package.origin {
            Origin::Index(checksum) => Some(Locked {
                name: name.clone(),
                version: package.manifest.package.version.clone(),
                checksum: checksum.clone(),
            }),
            Origin::Local(_) => None,
        });
    Lock {
        packages: locked.collect(),
    }
}

pub fn get<'a>(lock: &'a Lock, name: &PackageId) -> Option<&'a Locked> {
    lock.packages.iter().find(|p| p.name == *name)
}
