//! Which build of a game is in a folder, going by its programs.

use crate::platform::Platform;
use crate::program;
use crate::rel_path::RelPath;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// Folders within folders to look in: Unreal keeps its program three down.
const DEPTH: usize = 4;

/// Looks where the game's program is known to be, then from the top down, and stops at the
/// first folders that have programs: tools and installers tend to be further in.
pub fn platform(game: &Path, exe_dir: Option<&RelPath>) -> Option<Platform> {
    let known = exe_dir.and_then(|dir| best(&[game.join(dir.as_str())]));
    if known.is_some() {
        return known;
    }
    let mut level = vec![game.to_owned()];
    for _ in 0..DEPTH {
        let found = best(&level);
        if found.is_some() {
            return found;
        }
        level = level
            .iter()
            .flat_map(|dir| entries(dir))
            .filter(|path| path.is_dir())
            .collect();
    }
    None
}

/// Of the programs in these folders. A game's own build comes before Windows tools next to it,
/// and 64-bit before a 32-bit launcher.
fn best(dirs: &[PathBuf]) -> Option<Platform> {
    let programs = dirs
        .iter()
        .flat_map(|dir| entries(dir))
        .filter(|path| may_be_program(path));
    programs
        .filter_map(|path| program::platform(&head(&path)?))
        .min_by_key(|found| rank(*found))
}

fn rank(platform: Platform) -> u8 {
    match platform {
        Platform::MacArm64 => 0,
        Platform::MacX64 => 1,
        Platform::LinuxX64 => 2,
        Platform::LinuxArm64 => 3,
        Platform::LinuxX86 => 4,
        Platform::WindowsX64 => 5,
        Platform::WindowsArm64 => 6,
        Platform::WindowsX86 => 7,
        Platform::Any => 8,
    }
}

/// By name, so that only a few files need opening. Libraries aren't programs.
fn may_be_program(path: &Path) -> bool {
    let ending = path.extension().map(|e| e.to_string_lossy().to_lowercase());
    match ending.as_deref() {
        None => true,
        Some(ending) => ["exe", "x86_64", "x86", "x64", "bin", "arm64"].contains(&ending),
    }
}

fn head(path: &Path) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok().filter(|_| path.is_file())?;
    let mut head = Vec::new();
    file.take(program::HEAD).read_to_end(&mut head).ok()?;
    Some(head)
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).collect()
}
