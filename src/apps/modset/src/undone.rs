//! Versions that the player went back from, so that a set which updates by itself doesn't get them again.

use crate::config;
use crate::lock::{self, Lock, Locked};
use crate::set_name::SetName;
use anyhow::{Context, Result};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn load(config: &Path, set: &SetName) -> Result<Vec<Locked>> {
    Ok(lock::load(&file(config, set))?.packages)
}

/// Those that are in `before`, and another version in `after`.
pub fn add(config: &Path, set: &SetName, before: &[Locked], after: &[Locked]) -> Result<()> {
    let mut packages = load(config, set)?;
    let left = before
        .iter()
        .filter(|was| lock::get(after, &was.name).is_some_and(|now| now != *was));
    for was in left {
        if !packages.contains(was) {
            packages.push(was.clone());
        }
    }
    let file = file(config, set);
    std::fs::create_dir_all(file.parent().context("no folder for it")?)?;
    lock::save(
        &file,
        &Lock {
            game: None,
            packages,
        },
    )
}

/// As the player asked for the newest themselves.
pub fn forget(config: &Path, set: &SetName) -> Result<()> {
    let file = file(config, set);
    match std::fs::remove_file(&file) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(e).with_context(|| file.display().to_string())
        }
        Ok(()) | Err(_) => Ok(()),
    }
}

/// Next to the old locks, which have numbers for names.
fn file(config: &Path, set: &SetName) -> PathBuf {
    config::old_locks(config, set).join("undone.lock")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_changed() -> Result<()> {
        let config = std::env::temp_dir().join(format!("modset-undone-{}", std::process::id()));
        let set: SetName = "x".to_owned().try_into()?;
        let locked = |name: &str, version: u8| -> Result<Locked> {
            Ok(toml::from_str(&format!(
                "name = 'github:a/{name}'\nurl = 'https://a.b/c'\nsha256 = '{version:064}'"
            ))?)
        };
        let before = [locked("bad", 2)?, locked("same", 1)?];
        let after = [locked("bad", 1)?, locked("same", 1)?];
        add(&config, &set, &before, &after)?;
        add(&config, &set, &before, &after)?;
        let undone = load(&config, &set)?;
        forget(&config, &set)?;
        forget(&config, &set)?;
        let none = load(&config, &set)?;
        std::fs::remove_dir_all(&config)?;
        assert_eq!(undone, [locked("bad", 2)?]);
        assert!(none.is_empty());
        Ok(())
    }
}
