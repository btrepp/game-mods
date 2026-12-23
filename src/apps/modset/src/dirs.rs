//! Where modset keeps its config and downloads.

use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn home() -> Result<PathBuf> {
    std::env::home_dir().context("no home folder")
}

pub fn config() -> Result<PathBuf> {
    base(&["XDG_CONFIG_HOME", "APPDATA"], ".config")
}

pub fn cache() -> Result<PathBuf> {
    base(&["XDG_CACHE_HOME", "LOCALAPPDATA"], ".cache")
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
