//! What the player's browser has just downloaded.

use crate::digest::{self, Digest};
use crate::dirs;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, SystemTime};

/// Older ones would only take long to go through.
const RECENT: Duration = Duration::from_secs(24 * 60 * 60);

/// Files that were read before, with their size and time then.
pub type Seen = BTreeMap<PathBuf, (u64, SystemTime)>;

/// The folder it puts them in, if there is one.
pub fn folder() -> Result<Option<PathBuf>> {
    let home = dirs::home()?;
    let config = dirs::xdg("XDG_CONFIG_HOME", ".config")?;
    let named = std::fs::read_to_string(config.join("user-dirs.dirs")).ok();
    let named = named.and_then(|text| named_in(&text, &home));
    let folder = named.unwrap_or_else(|| home.join("Downloads"));
    Ok(Some(folder).filter(|folder| folder.is_dir()))
}

/// Linux desktops have `XDG_DOWNLOAD_DIR="$HOME/Downloads"` in a file.
fn named_in(text: &str, home: &Path) -> Option<PathBuf> {
    let mut lines = text.lines().map(str::trim);
    let value = lines.find_map(|line| line.strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let value = value.trim_matches('"');
    let path = match value.strip_prefix("$HOME/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(value),
    };
    path.is_absolute().then_some(path)
}

/// The archives there that weren't seen before, with their checksums.
pub fn fresh(folder: &Path, seen: &mut Seen, now: SystemTime) -> Result<Vec<(PathBuf, Digest)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).with_context(|| folder.display().to_string())? {
        let path = entry?.path();
        let Some(stamp) = path.metadata().ok().and_then(|meta| stamp(&meta)) else {
            continue; // it's gone again
        };
        if !(is_archive(&path) && is_recent(stamp, now)) || seen.get(&path) == Some(&stamp) {
            continue;
        }
        seen.insert(path.clone(), stamp);
        if let Ok(sha256) = digest::of_file(&path) {
            found.push((path, sha256));
        }
    }
    Ok(found)
}

/// Says when there may be something new in the folder, starting with now. The system knows when a file is
/// complete.
#[cfg(target_os = "linux")]
pub fn watch(folder: &Path) -> Result<Receiver<()>> {
    use nix::sys::inotify::{AddWatchFlags, InitFlags, Inotify};
    let inotify = Inotify::init(InitFlags::IN_CLOEXEC)?;
    // Browsers give a file its real name once they have all of it.
    let complete = AddWatchFlags::IN_CLOSE_WRITE | AddWatchFlags::IN_MOVED_TO;
    inotify.add_watch(folder, complete)?;
    let (to, news) = mpsc::channel();
    std::thread::spawn(move || while to.send(()).is_ok() && inotify.read_events().is_ok() {});
    Ok(news)
}

#[cfg(not(target_os = "linux"))]
pub fn watch(_: &Path) -> Result<Receiver<()>> {
    let (to, news) = mpsc::channel();
    std::thread::spawn(move || {
        while to.send(()).is_ok() {
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    Ok(news)
}

fn stamp(meta: &Metadata) -> Option<(u64, SystemTime)> {
    let modified = meta.is_file().then(|| meta.modified().ok()).flatten()?;
    Some((meta.len(), modified))
}

/// Browsers can start with an empty file. A time in the future is from a clock that was wrong.
fn is_recent((size, modified): (u64, SystemTime), now: SystemTime) -> bool {
    let age = now.duration_since(modified).unwrap_or_default();
    size > 0 && age < RECENT
}

fn is_archive(path: &Path) -> bool {
    let ending = path.extension().unwrap_or_default().to_string_lossy();
    ["zip", "7z", "gz"].contains(&ending.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_names_the_folder() {
        let named = |text: &str| named_in(text, Path::new("/home/me"));
        let folder = |path: &str| Some(PathBuf::from(path));
        if cfg!(windows) {
            return;
        }
        assert_eq!(
            named("# a comment\nXDG_DOWNLOAD_DIR=\"$HOME/Binaries\"\n"),
            folder("/home/me/Binaries")
        );
        assert_eq!(named("XDG_DOWNLOAD_DIR=\"/big/new\""), folder("/big/new"));
        assert_eq!(named("XDG_MUSIC_DIR=\"$HOME/Music\""), None);
    }

    #[test]
    fn each_recent_archive_once() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-browser-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let archive = dir.join("A mod (1).ZIP");
        std::fs::write(&archive, "mod")?;
        std::fs::write(dir.join("empty.zip"), "")?;
        std::fs::write(dir.join("other.zip.part"), "half")?;
        let written = archive.metadata()?.modified()?;
        let mut seen = Seen::new();
        let mut at = |after: u64| fresh(&dir, &mut seen, written + Duration::from_secs(after));
        let (once, again) = (at(5)?, at(6)?);
        std::fs::write(&archive, "a longer mod")?;
        let changed = at(60)?;
        let mut unseen = Seen::new();
        let old = fresh(&dir, &mut unseen, written + RECENT * 2)?;
        std::fs::remove_dir_all(&dir)?;
        assert_eq!(once, [(archive.clone(), digest::of(b"mod"))]);
        assert!(again.is_empty());
        assert_eq!(changed, [(archive, digest::of(b"a longer mod"))]);
        assert!(old.is_empty());
        Ok(())
    }
}
