//! The player's files: `config.toml`, and `sets/<name>.toml` for each set of mods, with a `<name>.lock` next to it.

use crate::channel::Channel;
use crate::choice;
use crate::control::{Control, Files};
use crate::manifest::{Game, Manifest, Origin, Package};
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Where the sets are, with any files of their own.
pub fn sets_dir(dir: &Path) -> PathBuf {
    dir.join("sets")
}

pub fn lock_file(dir: &Path, set: &SetName) -> PathBuf {
    sets_dir(dir).join(format!("{set}.lock"))
}

/// Its locks from before each update.
pub fn old_locks(dir: &Path, set: &SetName) -> PathBuf {
    dir.join("old-locks").join(set.to_string())
}

pub fn set_file(dir: &Path, set: &SetName) -> PathBuf {
    sets_dir(dir).join(format!("{set}.toml"))
}

/// The player's `config.toml`, which is about modset itself.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Preferences {
    pub launch_options: Control,
    pub files: Files,
    pub channel: Channel,
    /// Whether modset gets newer versions of itself without being asked.
    pub auto_update: bool,
    /// The sets that get newer mods without being asked, while they're applied.
    pub auto_update_sets: BTreeSet<SetName>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            launch_options: Control::default(),
            files: Files::default(),
            channel: Channel::default(),
            auto_update: true,
            auto_update_sets: BTreeSet::new(),
        }
    }
}

pub fn preferences(dir: &Path) -> Result<Preferences> {
    let file = dir.join("config.toml");
    let text = match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        read => read.with_context(|| format!("reading {}", file.display()))?,
    };
    toml::from_str(&text).with_context(|| format!("in {}", file.display()))
}

/// Every set the player has.
pub fn sets(dir: &Path) -> Result<Vec<SetName>> {
    let dir = sets_dir(dir);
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
    if matches!(manifest.game, Some(Game::Beside)) {
        bail!("{}: a set's game needs an address", file.display());
    }
    let base = file.parent().unwrap_or(Path::new("/")).to_owned();
    choice::anchor(&mut manifest.overrides, &base);
    let origin = Origin::Local(base);
    Ok(Package {
        origin,
        manifest,
        lock: Vec::new(), // its own is for modset, next to it
    })
}
