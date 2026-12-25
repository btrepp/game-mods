//! What's in a game's folder, from the top down. It doesn't go all the way, as games can have a lot.

use std::path::{Path, PathBuf};

/// Folders within folders to look in: Unreal keeps its program three down.
const DEPTH: usize = 4;

/// What's in the folder itself, then what's in all the folders in that, and so on.
pub fn of(dir: &Path) -> impl Iterator<Item = Vec<PathBuf>> {
    let next = |level: &Vec<PathBuf>| {
        let folders = level.iter().filter(|path| path.is_dir());
        Some(folders.flat_map(|dir| entries(dir)).collect())
    };
    std::iter::successors(Some(entries(dir)), next).take(DEPTH)
}

pub fn entries(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).collect()
}
