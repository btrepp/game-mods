//! Which build of a game is in a folder, going by its programs.

use crate::levels;
use crate::platform::Platform;
use crate::program;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// Stops at the first folders that have programs: tools and installers tend to be further in.
pub fn platform(game: &Path) -> Option<Platform> {
    levels::of(game).find_map(|level| best(&level))
}

/// Of the programs here. A game's own build comes before Windows tools next to it, and 64-bit before
/// a 32-bit launcher.
fn best(level: &[PathBuf]) -> Option<Platform> {
    let programs = level.iter().filter(|path| may_be_program(path));
    programs
        .filter_map(|path| program::platform(&head(path)?))
        .min_by_key(|found| rank(*found))
}

/// Whether there's a Windows program in this folder.
pub fn has_windows_program(dir: &Path) -> bool {
    let mut entries = levels::entries(dir).into_iter();
    entries.any(|path| {
        path.extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("exe"))
    })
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
