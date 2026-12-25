//! Where modset keeps its config, its downloads and what it did.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn home() -> Result<PathBuf> {
    std::env::home_dir().context("no home folder")
}

pub fn config() -> Result<PathBuf> {
    base(&["XDG_CONFIG_HOME", "APPDATA"], ".config")
}

pub fn cache() -> Result<PathBuf> {
    Ok(base(&["XDG_CACHE_HOME", "LOCALAPPDATA"], ".cache")?.join("downloads"))
}

/// For files that are only there while modset runs. `/tmp` can be in memory, which is too small for some.
pub fn temporary() -> Result<PathBuf> {
    if cfg!(test) {
        return Ok(std::env::temp_dir());
    }
    let dir = base(&["XDG_CACHE_HOME", "LOCALAPPDATA"], ".cache")?;
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    Ok(dir)
}

/// Downloads that the player put there. Unlike the cache, modset can't get these again.
pub fn manual() -> Result<PathBuf> {
    Ok(base(&["XDG_DATA_HOME", "LOCALAPPDATA"], ".local/share")?.join("manual"))
}

/// What goes over the games' own folders.
pub fn layers() -> Result<PathBuf> {
    Ok(base(&["XDG_DATA_HOME", "LOCALAPPDATA"], ".local/share")?.join("layers"))
}

/// Not with the config, which players may copy to another computer.
pub fn state() -> Result<PathBuf> {
    Ok(base(&["XDG_STATE_HOME", "LOCALAPPDATA"], ".local/state")?.join("games"))
}

/// The tools that made settings, to undo them with.
pub fn tools() -> Result<PathBuf> {
    Ok(base(&["XDG_STATE_HOME", "LOCALAPPDATA"], ".local/state")?.join("tools"))
}

/// One of the desktop's own folders, rather than modset's.
pub fn xdg(var: &str, fallback: &str) -> Result<PathBuf> {
    let set = std::env::var_os(var).map(PathBuf::from);
    match set.filter(|dir| dir.is_absolute()) {
        Some(dir) => Ok(dir),
        None => Ok(home()?.join(fallback)),
    }
}

/// The full path, without the prefix that Windows puts in front.
pub fn full(path: &Path) -> std::io::Result<PathBuf> {
    let full = path.canonicalize()?;
    let plain = full.to_str().and_then(|text| text.strip_prefix(r"\\?\"));
    // Only a path on a drive means the same without it.
    let drive = plain.filter(|text| text.get(1..3) == Some(r":\"));
    Ok(drive.map(PathBuf::from).unwrap_or(full))
}

fn base(vars: &[&str], fallback: &str) -> Result<PathBuf> {
    let set = vars
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .find(|p| p.is_absolute());
    let dir = match set {
        Some(dir) => dir,
        None => home()?.join(fallback),
    };
    Ok(dir.join("modset"))
}
