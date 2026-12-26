//! `<name>.lock`, next to the set: exactly what was last picked.

use crate::choice::GamePlace;
use crate::game_dir;
use crate::git_object::ObjectId;
use crate::manifest::Origin;
use crate::moment::Moment;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::Path;

/// Of a set's.
const HEADER: &str = "# Written by modset. Run `modset update` to pick the newest versions.\n\n";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Lock {
    /// Where the game is, to find it again even if the set is gone or broken.
    pub game: Option<GamePlace>,
    #[serde(default, rename = "package")]
    pub packages: Vec<Locked>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Locked {
    pub name: PackageId,
    /// Where the set says to get it instead.
    pub from: Option<PackageId>,
    /// When that version came out, if there's telling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<Moment>,
    pub commit: ObjectId,
}

pub fn load(path: &Path) -> Result<Lock> {
    match std::fs::read_to_string(path) {
        Ok(text) => read(&text).with_context(|| format!("in {}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Lock::default()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Packages could be releases and links until 2026-12-26. Those had no commit, and are gone.
fn read(text: &str) -> Result<Lock> {
    let mut lock: toml::Table = toml::from_str(text)?;
    if let Some(toml::Value::Array(packages)) = lock.get_mut("package") {
        packages.retain(|package| package.get("commit").is_some());
    }
    Ok(lock.try_into()?)
}

pub fn save(path: &Path, lock: &Lock) -> Result<()> {
    write(path, HEADER, lock)
}

pub fn write(path: &Path, header: &str, lock: &Lock) -> Result<()> {
    let text = format!("{header}{}", toml::to_string(lock)?);
    // A game may be starting, which reads it too.
    game_dir::replace(path, text.into_bytes())
        .with_context(|| format!("writing {}", path.display()))
}

/// Packages from folders aren't locked: they're whatever is in there.
pub fn of(game: Option<GamePlace>, packages: &Packages) -> Lock {
    let mut locked: Vec<Locked> = packages
        .values()
        .filter_map(|package| match &package.origin {
            Origin::Git { locked, .. } => Some((**locked).clone()),
            Origin::Local(_) => None,
        })
        .collect();
    locked.sort_by(|a, b| a.name.cmp(&b.name));
    locked.dedup_by(|a, b| a.name == b.name); // a mod and its game can be in one package
    Lock {
        game,
        packages: locked,
    }
}

pub fn get<'a>(picks: &'a [Locked], name: &PackageId) -> Option<&'a Locked> {
    picks.iter().find(|p| p.name == *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_what_is_not_in_git() -> Result<()> {
        let of = |name: &str, more: &str| {
            format!("[[package]]\nname = '{name}'\n{more}\nurl = 'x'\nsha256 = 'x'\n")
        };
        let commit = format!("commit = '{}'", "a".repeat(40));
        let old = of("github:a/b", "release = 'v1'") + &of("git+https://a/b", &commit);
        assert_eq!(read(&old)?.packages.len(), 1);
        Ok(())
    }
}
