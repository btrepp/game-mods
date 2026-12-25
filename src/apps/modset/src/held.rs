//! Sets that couldn't update by themselves, and why. Nobody sees that happen, so `modset list` says it.

use crate::dirs;
use crate::game_dir;
use crate::set_name::SetName;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub type Held = BTreeMap<String, String>;

/// Nothing, if there's no telling: it's only something to show.
pub fn load() -> Held {
    let bytes = file().and_then(|file| Ok(std::fs::read(file)?));
    bytes
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(held: &Held) -> Result<()> {
    let file = file()?;
    if held.is_empty() && !file.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(file.parent().context("no folder for it")?)?;
    game_dir::replace(&file, serde_json::to_vec_pretty(held)?)
}

pub fn forget(set: &SetName) -> Result<()> {
    let mut held = load();
    held.remove(&set.to_string());
    save(&held)
}

fn file() -> Result<PathBuf> {
    let games = dirs::state()?;
    let dir = games.parent().context("no folder for modset's records")?;
    Ok(dir.join("held-updates.json"))
}
