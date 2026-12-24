//! `<name>.lock`, next to the game's list: exactly what was last picked.

use crate::choice::GamePlace;
use crate::digest::Digest;
use crate::link::Link;
use crate::manifest::Origin;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

const HEADER: &str = "# Written by modset. Run `modset update` to pick the newest releases.\n\n";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Lock {
    /// The game the mods were for, to find it again once none are listed.
    pub game: Option<GamePlace>,
    /// With no set.
    #[serde(default, rename = "package")]
    pub packages: Vec<Locked>,
    /// With each set that's been used.
    #[serde(default, rename = "set")]
    pub sets: BTreeMap<PackageId, Vec<Locked>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Locked {
    pub name: PackageId,
    /// Where the list says to get it instead.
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

/// The lock after picking these packages. Other sets keep theirs, to switch back to.
pub fn with(
    lock: &Lock,
    set: Option<&PackageId>,
    game: Option<GamePlace>,
    packages: &Packages,
) -> Lock {
    let picked = locked(packages);
    let mut lock = lock.clone();
    lock.game = game;
    match set {
        None => lock.packages = picked,
        Some(set) => {
            lock.sets.insert(set.clone(), picked);
        }
    }
    lock
}

/// Packages from folders aren't locked: they're whatever is in there.
fn locked(packages: &Packages) -> Vec<Locked> {
    let locked = packages
        .values()
        .filter_map(|package| match &package.origin {
            Origin::Download { locked, .. } => Some((**locked).clone()),
            Origin::Local(_) => None,
        });
    locked.collect()
}

/// What was picked for a set, or for the game's list on its own.
pub fn picks<'a>(lock: &'a Lock, set: Option<&PackageId>) -> &'a [Locked] {
    match set {
        None => &lock.packages,
        Some(set) => lock.sets.get(set).map_or(&[], Vec::as_slice),
    }
}

pub fn get<'a>(picks: &'a [Locked], name: &PackageId) -> Option<&'a Locked> {
    picks.iter().find(|p| p.name == *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_keep_their_own_picks() -> Result<()> {
        let (vr, tv) = (
            "set:vr".to_owned().try_into()?,
            "github:t/tv".to_owned().try_into()?,
        );
        let a: Locked = toml::from_str(&format!(
            "name = 'github:t/a'\nurl = 'https://a.b/a.zip'\nsha256 = '{}'",
            "0".repeat(64)
        ))?;
        let lock = Lock {
            sets: BTreeMap::from([(PackageId::clone(&vr), vec![a.clone()])]),
            ..Lock::default()
        };
        let lock = with(&lock, Some(&tv), None, &Packages::new());
        let lock: Lock = toml::from_str(&toml::to_string(&lock)?)?;
        assert_eq!(picks(&lock, Some(&vr)), [a]);
        assert!(picks(&lock, Some(&tv)).is_empty() && picks(&lock, None).is_empty());
        Ok(())
    }
}
