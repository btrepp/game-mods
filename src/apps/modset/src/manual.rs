//! The folder for files that the player downloaded, like from sites that need an account. Files in
//! it can have any name, as they're found by checksum.

use crate::digest::{self, Digest};
use crate::dirs;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static FOUND: OnceLock<BTreeMap<Digest, PathBuf>> = OnceLock::new();

/// Where the file with this checksum is, if the player has put it in the folder.
pub fn file(sha256: &Digest) -> Result<Option<&'static Path>> {
    // They can be big, so they're only read once.
    let found = match FOUND.get() {
        Some(found) => found,
        None => {
            let found = files(&dirs::manual()?)?;
            FOUND.get_or_init(|| found)
        }
    };
    Ok(found.get(sha256).map(PathBuf::as_path))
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
