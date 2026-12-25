//! A folder that mods go in: a plain one, or the game's with modset's own layered over it, as the
//! game will see them together.

use crate::rel_path::{RelPath, fold};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Tree {
    /// Where changes go.
    pub own: PathBuf,
    /// The game's folder, if `own` is only layered over it. It's never changed.
    pub below: Option<PathBuf>,
}

/// Where something in a tree is, or would go.
#[derive(Clone, Debug)]
pub struct Place {
    pub own: PathBuf,
    /// `None` too if `own` hides what's below.
    pub below: Option<PathBuf>,
}

/// At the end of the name of what's out of the way.
pub const ASIDE: &str = ".modset-off";

/// What's there already keeps its letter case, also if it's out of the way, or Linux would have a second folder that the game
/// never looks in.
pub fn find(tree: &Tree, path: &RelPath) -> Place {
    let start = Place {
        own: tree.own.clone(),
        below: tree.below.clone(),
    };
    path.as_str().split('/').fold(start, |dir, name| {
        let there =
            named(&dir.own, name).or_else(|| dir.below.as_ref().and_then(|dir| named(dir, name)));
        let there = there.or_else(|| {
            let aside = named(&dir.own, &format!("{name}{ASIDE}"))?;
            Some(aside.to_str()?.strip_suffix(ASIDE)?.into())
        });
        let name = there.unwrap_or_else(|| name.into());
        let own = dir.own.join(&name);
        let below = dir.below.filter(|_| !is_gone(&own) && !is_opaque(&own));
        Place {
            below: below.map(|dir| dir.join(&name)),
            own,
        }
    })
}

/// The file or folder that the game sees there.
pub fn seen(place: &Place) -> Option<&Path> {
    let is = |path: &&Path| path.symlink_metadata().is_ok();
    let own = Some(place.own.as_path()).filter(is);
    own.filter(|own| !is_gone(own))
        .or_else(|| place.below.as_deref().filter(is))
}

/// Whether it's the mark that says something below isn't there. The game leaves these too, for what it
/// deletes.
pub fn is_gone(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| is_mark(&meta))
}

/// Whether it's a folder that hides all of the one below: the game deleted that, and made it again.
#[cfg(target_os = "linux")]
pub fn is_opaque(dir: &Path) -> bool {
    let mark = xattr::get(dir, OPAQUE);
    mark.is_ok_and(|mark| mark.as_deref() == Some(b"y"))
}

#[cfg(not(target_os = "linux"))]
pub fn is_opaque(_: &Path) -> bool {
    false
}

/// Shows the one below again, along with what's in it.
#[cfg(target_os = "linux")]
pub fn clear_opaque(dir: &Path) -> Result<()> {
    Ok(xattr::remove(dir, OPAQUE)?)
}

#[cfg(not(target_os = "linux"))]
pub fn clear_opaque(_: &Path) -> Result<()> {
    Ok(())
}

#[cfg(target_os = "linux")]
const OPAQUE: &str = "user.overlay.opaque";

#[cfg(unix)]
fn is_mark(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
    meta.file_type().is_char_device() && meta.rdev() == 0
}

#[cfg(not(unix))]
fn is_mark(_: &std::fs::Metadata) -> bool {
    false
}

/// Marks it as not there. Any user can: Linux allows it for this one kind of device.
#[cfg(target_os = "linux")]
pub fn mark_gone(path: &Path) -> Result<()> {
    use nix::sys::stat::{Mode, SFlag, mknod};
    mknod(path, SFlag::S_IFCHR, Mode::empty(), 0)
        .with_context(|| format!("hiding {}", path.display()))
}

#[cfg(not(target_os = "linux"))]
pub fn mark_gone(path: &Path) -> Result<()> {
    Err(anyhow::anyhow!("only Linux has layers")).with_context(|| path.display().to_string())
}

/// Makes `dir` in modset's own folder, also where something was marked as not there.
pub fn make_dir(tree: &Tree, dir: &Path) -> Result<()> {
    let marked = dir
        .ancestors()
        .take_while(|dir| *dir != tree.own)
        .find(|dir| is_gone(dir));
    if let Some(marked) = marked {
        std::fs::remove_file(marked)?;
    }
    Ok(std::fs::create_dir_all(dir)?)
}

/// What's in `dir` by that name, or else by that name in other letter case.
fn named(dir: &Path, name: &str) -> Option<std::ffi::OsString> {
    if dir.join(name).symlink_metadata().is_ok() {
        return Some(name.into());
    }
    let names = dir
        .read_dir()
        .ok()?
        .flatten()
        .map(|entry| entry.file_name());
    names
        .filter(|there| {
            there
                .to_str()
                .is_some_and(|there| fold(there) == fold(name))
        })
        .min()
}
