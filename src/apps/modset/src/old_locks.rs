//! A set's locks from before each update, numbered from the oldest.

use crate::config;
use crate::lock::{self, Lock};
use crate::set_name::SetName;
use anyhow::{Context, Result};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub struct Old {
    number: u32,
    pub file: PathBuf,
}

/// The newest first.
pub fn all(config: &Path, set: &SetName) -> Result<Vec<Old>> {
    let dir = config::old_locks(config, set);
    let entries = match dir.read_dir() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        read => read.with_context(|| format!("reading {}", dir.display()))?,
    };
    let mut all = Vec::new();
    for entry in entries {
        let file = entry?.path();
        let name = file.file_name().and_then(|name| name.to_str());
        let number = name
            .and_then(|name| name.strip_suffix(".lock"))
            .and_then(|number| number.parse().ok());
        all.extend(number.map(|number| Old { number, file }));
    }
    all.sort_by_key(|old| std::cmp::Reverse(old.number));
    Ok(all)
}

/// Unless there's nothing in it to go back to.
pub fn keep(config: &Path, set: &SetName, lock: &Lock) -> Result<()> {
    if lock.packages.is_empty() {
        return Ok(());
    }
    let newest = all(config, set)?.first().map_or(0, |old| old.number);
    let number = newest.checked_add(1).context("too many old locks")?;
    let dir = config::old_locks(config, set);
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    lock::save(&dir.join(format!("{number}.lock")), lock)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_order_past_nine() -> Result<()> {
        let config = std::env::temp_dir().join(format!("modset-old-locks-{}", std::process::id()));
        let set: SetName = "x".to_owned().try_into()?;
        let sha256 = "0".repeat(64);
        let lock: Lock = toml::from_str(&format!(
            "[[package]]\nname = 'github:a/b'\nurl = 'https://a.b/c'\nsha256 = '{sha256}'"
        ))?;
        keep(&config, &set, &Lock::default())?;
        assert!(all(&config, &set)?.is_empty(), "nothing in it");
        for _ in 0..11 {
            keep(&config, &set, &lock)?;
        }
        let found = all(&config, &set)?;
        std::fs::remove_dir_all(&config)?;
        let numbers: Vec<u32> = found.iter().map(|old| old.number).collect();
        assert_eq!(numbers, (1..=11).rev().collect::<Vec<_>>());
        Ok(())
    }
}
