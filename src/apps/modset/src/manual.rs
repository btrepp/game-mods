//! The folder for files that the player downloaded, like from sites that need an account. Files in
//! it can have any name, as they're found by checksum.

use crate::digest::{self, Digest};
use crate::dirs;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// They can be big, so they're only read once.
static FOUND: Mutex<Option<BTreeMap<Digest, PathBuf>>> = Mutex::new(None);

/// Where the file with this checksum is, if the player has put it in the folder.
pub fn file(sha256: &Digest) -> Result<Option<PathBuf>> {
    let mut known = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    let found = match known.take() {
        Some(found) => found,
        None => files(&dirs::manual()?)?,
    };
    Ok(known.insert(found).get(sha256).cloned())
}

/// Puts a copy of `file` in the folder, as players tidy up where they download to.
pub fn add(file: &Path, sha256: &Digest) -> Result<()> {
    let dir = dirs::manual()?;
    let to = copy_into(&dir, file, sha256)?;
    let mut known = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = known.as_mut() {
        found.insert(sha256.clone(), to);
    }
    Ok(())
}

fn copy_into(dir: &Path, file: &Path, sha256: &Digest) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    let named = dir.join(file.file_name().context("it has no name")?);
    // Another file there may have that name.
    let to = if named.exists() {
        dir.join(sha256.to_string())
    } else {
        named
    };
    std::fs::copy(file, &to).with_context(|| format!("copying it to {}", to.display()))?;
    Ok(to)
}

fn files(dir: &Path) -> Result<BTreeMap<Digest, PathBuf>> {
    if !dir.exists() {
        return Ok(BTreeMap::new());
    }
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let path = entry?.path();
        if path.is_file() {
            let sha256 = digest::of_file(&path).with_context(|| path.display().to_string())?;
            files.insert(sha256, path);
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_replaces_another() -> Result<()> {
        let top = std::env::temp_dir().join(format!("modset-manual-add-{}", std::process::id()));
        let (from, dir) = (top.join("mod.zip"), top.join("manual"));
        std::fs::create_dir_all(&top)?;
        for text in ["one", "two"] {
            std::fs::write(&from, text)?;
            copy_into(&dir, &from, &digest::of(text.as_bytes()))?;
        }
        let found = files(&dir);
        std::fs::remove_dir_all(&top)?;
        let two = digest::of(b"two");
        let all = [
            (digest::of(b"one"), dir.join("mod.zip")),
            (two.clone(), dir.join(two.to_string())),
        ];
        assert_eq!(found?, BTreeMap::from(all));
        Ok(())
    }

    #[test]
    fn finds_files_by_checksum() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-manual-{}", std::process::id()));
        assert!(files(&dir)?.is_empty());
        std::fs::create_dir_all(dir.join("folder"))?;
        let mod_file = dir.join("Any name (1).zip");
        std::fs::write(&mod_file, "mod")?;
        let found = files(&dir);
        std::fs::remove_file(&mod_file)?;
        std::fs::remove_dir(dir.join("folder"))?;
        std::fs::remove_dir(&dir)?;
        assert_eq!(found?, BTreeMap::from([(digest::of(b"mod"), mod_file)]));
        Ok(())
    }
}
