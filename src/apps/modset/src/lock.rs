//! `<name>.lock`, next to the game's list: exactly what was last picked.

use crate::digest::Digest;
use crate::link::Link;
use crate::manifest::Origin;
use crate::package_id::PackageId;
use crate::patch::GamePlace;
use crate::resolve::Packages;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::Path;

const HEADER: &str = "# Written by modset. Run `modset update` to pick the newest releases.\n\n";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Lock {
    /// The game the mods were for, to find it again once none are listed.
    pub game: Option<GamePlace>,
    #[serde(default, rename = "package")]
    pub packages: Vec<Locked>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Locked {
    pub name: PackageId,
    /// What it was patched with, if it came from there instead.
    pub from: Option<PackageId>,
    /// Its GitHub release, for people to read.
    pub release: Option<String>,
    pub url: Link,
    pub sha256: Digest,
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

/// Packages from folders aren't locked: they're whatever is in there.
pub fn of(game: Option<GamePlace>, packages: &Packages) -> Lock {
    let locked = packages
        .values()
        .filter_map(|package| match &package.origin {
            Origin::Download { locked, .. } => Some((**locked).clone()),
            Origin::Local(_) => None,
        });
    Lock {
        game,
        packages: locked.collect(),
    }
}

pub fn get<'a>(lock: &'a Lock, name: &PackageId) -> Option<&'a Locked> {
    lock.packages.iter().find(|p| p.name == *name)
}
