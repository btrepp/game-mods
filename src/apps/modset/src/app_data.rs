//! Where a game's app data is, as the game sees it, whether or not it's there yet.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AppData {
    /// `%LOCALAPPDATA%`
    pub local: PathBuf,
    /// `%APPDATA%`
    pub roaming: PathBuf,
}

/// Windows' own, for this player.
pub fn windows() -> Option<AppData> {
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    Some(AppData {
        local: folder("LOCALAPPDATA")?,
        roaming: folder("APPDATA")?,
    })
}

/// In a Proton prefix.
pub fn proton(prefix: &Path) -> AppData {
    let all = prefix.join("drive_c/users/steamuser/AppData");
    AppData {
        local: all.join("Local"),
        roaming: all.join("Roaming"),
    }
}
