//! Reading and changing files in a game folder, or another place that mods install to.

use crate::content::{self, Content};
use crate::rel_path::RelPath;
use crate::tree::{self, ASIDE, Place, Tree};
use anyhow::{Context, Result, bail};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn exists(tree: &Tree, path: &RelPath) -> bool {
    tree::seen(&tree::find(tree, path)).is_some_and(Path::exists)
}

/// Its contents, or `None` if it isn't there.
pub fn read(tree: &Tree, path: &RelPath) -> Result<Option<Content>> {
    let place = inside(tree, path)?;
    let Some(file) = tree::seen(&place) else {
        return Ok(None);
    };
    contents(file).with_context(|| format!("reading {path}"))
}

/// Only modset's own, or only the game's under that.
pub fn read_own(tree: &Tree, path: &RelPath) -> Result<Option<Content>> {
    let own = inside(tree, path)?.own;
    if tree::is_gone(&own) {
        return Ok(None);
    }
    contents(&own).with_context(|| format!("reading {path}"))
}

pub fn read_below(tree: &Tree, path: &RelPath) -> Result<Option<Content>> {
    let below = inside(tree, path)?.below;
    let found = below.as_deref().map(contents).transpose();
    Ok(found.with_context(|| format!("reading {path}"))?.flatten())
}

/// Whether it can be run, or the one that's aside can.
#[cfg(unix)]
pub fn is_executable(tree: &Tree, path: &RelPath) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt as _;
    let place = inside(tree, path)?;
    let seen = tree::seen(&place).map(Path::to_owned);
    let file = seen.unwrap_or_else(|| aside(&place.own));
    let about = file.metadata();
    Ok(about.is_ok_and(|about| about.permissions().mode() & 0o111 != 0))
}

#[cfg(not(unix))]
pub fn is_executable(_: &Tree, _: &RelPath) -> Result<bool> {
    Ok(false)
}

/// Whether modset's own has it, or hides it.
pub fn has_own(tree: &Tree, path: &RelPath) -> Result<bool> {
    let place = inside(tree, path)?;
    Ok(place.below.is_none() || place.own.symlink_metadata().is_ok())
}

fn contents(file: &Path) -> Result<Option<Content>> {
    match content::of_file(file) {
        Ok(content) => Ok(Some(content)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn write(tree: &Tree, path: &RelPath, content: &Content, executable: bool) -> Result<()> {
    let place = inside(tree, path)?;
    let below = place.below.as_deref().map(contents).transpose();
    let is_right = |below: Content| content::is_same(&below, content);
    // The game's own is right again, so there's no need for another over it.
    if !executable
        && below.is_ok_and(|below| {
            below
                .flatten()
                .is_some_and(|b| is_right(b).unwrap_or(false))
        })
    {
        return remove(tree, path);
    }
    if let Some(dir) = place.own.parent() {
        tree::make_dir(tree, dir)?;
    }
    swap_in(&place.own, content, executable).with_context(|| format!("writing {path}"))
}

/// Deletes the file, then any folders that leaves empty. Never what's below.
pub fn remove(tree: &Tree, path: &RelPath) -> Result<()> {
    let place = inside(tree, path)?;
    match std::fs::remove_file(&place.own) {
        Err(e) if e.kind() == ErrorKind::NotFound && place.below.is_some() => return Ok(()),
        done => done.with_context(|| format!("removing {path}"))?,
    }
    drop_empty(tree, &place.own);
    Ok(())
}

fn drop_empty(tree: &Tree, file: &Path) {
    for dir in file.ancestors().skip(1).take_while(|dir| *dir != tree.own) {
        if std::fs::remove_dir(dir).is_err() {
            break; // not empty
        }
    }
}

pub fn is_there(tree: &Tree, path: &RelPath) -> Result<bool> {
    Ok(tree::seen(&inside(tree, path)?).is_some_and(Path::exists))
}

pub fn is_aside(tree: &Tree, path: &RelPath) -> Result<bool> {
    let own = inside(tree, path)?.own;
    let is_marked = tree::is_gone(&own) || tree::is_opaque(&own);
    Ok(aside(&own).exists() || (tree.below.is_some() && is_marked))
}

/// Renames the game's own file or folder, so that the game doesn't find it. What's there is newer
/// than what's aside already, if Steam brought it back. With layers, it's only marked as not there.
pub fn set_aside(tree: &Tree, path: &RelPath) -> Result<()> {
    let own = inside(tree, path)?.own;
    let context = || format!("moving {path} out of the way");
    if tree::is_gone(&own) {
        return Ok(());
    }
    move_all(&own, &aside(&own), true).with_context(context)?;
    if tree.below.is_some() {
        if let Some(dir) = own.parent() {
            tree::make_dir(tree, dir)?;
        }
        tree::mark_gone(&own)?;
    }
    Ok(())
}

pub fn put_back(tree: &Tree, path: &RelPath) -> Result<()> {
    let own = inside(tree, path)?.own;
    if tree::is_gone(&own) {
        std::fs::remove_file(&own)?;
    }
    if tree::is_opaque(&own) {
        tree::clear_opaque(&own)?;
    }
    move_all(&aside(&own), &own, false).with_context(|| format!("putting {path} back"))?;
    if tree.below.is_some() {
        drop_empty(tree, &own);
    }
    Ok(())
}

/// A file in a folder that's aside, or that file itself.
pub fn read_aside(tree: &Tree, folder: &RelPath, file: &RelPath) -> Result<Option<Content>> {
    let away = RelPath::try_from(format!("{folder}{ASIDE}"))?;
    let names = file
        .as_str()
        .split('/')
        .skip(folder.as_str().split('/').count());
    let rest: Vec<&str> = names.collect();
    let away = match rest.as_slice() {
        [] => away,
        rest => RelPath::try_from(format!("{away}/{}", rest.join("/")))?,
    };
    match (read(tree, &away)?, &tree.below) {
        (None, Some(game)) => read(&plain(game), file),
        (found, _) => Ok(found),
    }
}

/// A folder with nothing under it.
pub fn plain(dir: &Path) -> Tree {
    Tree {
        own: dir.to_owned(),
        below: None,
    }
}

fn aside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(ASIDE);
    name.into()
}

/// Moves a file, or all in a folder. For what's at both, either the one that moves is `newer`, or the
/// one that's there. The other is deleted.
fn move_all(from: &Path, to: &Path, newer: bool) -> Result<()> {
    let is = |path: &Path| path.symlink_metadata().ok();
    match (is(from), is(to)) {
        (None, _) => {}
        (Some(_), None) => std::fs::rename(from, to)?,
        (Some(a), Some(b)) if a.is_dir() && b.is_dir() => {
            for entry in from.read_dir()? {
                let name = entry?.file_name();
                move_all(&from.join(&name), &to.join(&name), newer)?;
            }
            std::fs::remove_dir(from)?;
        }
        (Some(a), Some(b)) if a.is_dir() || b.is_dir() => bail!(
            "{} and {} should both be files, or both folders",
            from.display(),
            to.display()
        ),
        (Some(_), Some(_)) if newer => std::fs::rename(from, to)?,
        (Some(_), Some(_)) => std::fs::remove_file(from)?,
    }
    Ok(())
}

pub fn replace(file: &Path, bytes: Vec<u8>) -> Result<()> {
    swap_in(file, &Content::Here(bytes), false)
}

/// The whole file at once, so an interrupted write never leaves half of it.
fn swap_in(file: &Path, content: &Content, executable: bool) -> Result<()> {
    let mut temp = file.as_os_str().to_owned();
    temp.push(".modset-tmp");
    content::write(content, &mut std::fs::File::create(&temp)?)?;
    if executable {
        make_executable(Path::new(&temp))?;
    }
    std::fs::rename(&temp, file)?;
    Ok(())
}

/// Where `path` is, refusing one that a symlink takes elsewhere.
fn inside(tree: &Tree, path: &RelPath) -> Result<Place> {
    let place = tree::find(tree, path);
    let is_linked = |file: &Path, top: &Path| {
        let mut dirs = file.ancestors().take_while(|dir| *dir != top);
        dirs.any(|dir| dir.symlink_metadata().is_ok_and(|meta| meta.is_symlink()))
    };
    let below = place.below.as_ref().zip(tree.below.as_ref());
    if is_linked(&place.own, &tree.own) || below.is_some_and(|(file, top)| is_linked(file, top)) {
        bail!("{path} goes through a symlink; not touching it")
    }
    Ok(place)
}

#[cfg(unix)]
pub fn make_executable(file: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(std::fs::set_permissions(
        file,
        std::fs::Permissions::from_mode(0o755),
    )?)
}

#[cfg(not(unix))]
pub fn make_executable(_: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(tree: &Tree, path: &RelPath, bytes: &[u8], executable: bool) -> Result<()> {
        write(tree, path, &Content::Here(bytes.to_vec()), executable)
    }

    fn bytes(tree: &Tree, path: &RelPath) -> Result<Option<Vec<u8>>> {
        read(tree, path)?.map(content::into_bytes).transpose()
    }

    fn aside_bytes(tree: &Tree, folder: &RelPath, file: &RelPath) -> Result<Option<Vec<u8>>> {
        let found = read_aside(tree, folder, file)?;
        found.map(content::into_bytes).transpose()
    }

    #[test]
    fn puts_the_newest_back() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-hide-{}", std::process::id()));
        let game = plain(&dir);
        let path = |text: &str| RelPath::try_from(text.to_owned());
        let (folder, both, old) = (path("x")?, path("x/both")?, path("x/deep/old")?);
        let text =
            |file| bytes(&game, file).map(|b| b.map(|b| String::from_utf8_lossy(&b).into_owned()));
        put(&game, &both, b"old", false)?;
        put(&game, &old, b"old", false)?;
        set_aside(&game, &folder)?;
        assert!(!is_there(&game, &folder)? && is_aside(&game, &folder)?);
        assert_eq!(aside_bytes(&game, &folder, &old)?, Some(b"old".to_vec()));
        // Steam brings one back, before modset runs again and after.
        put(&game, &both, b"new", false)?;
        set_aside(&game, &folder)?;
        assert_eq!(aside_bytes(&game, &folder, &both)?, Some(b"new".to_vec()));
        put(&game, &both, b"newer", false)?;
        put_back(&game, &folder)?;
        assert_eq!(text(&both)?.as_deref(), Some("newer"));
        assert_eq!(text(&old)?.as_deref(), Some("old"));
        assert!(!is_aside(&game, &folder)?);
        remove(&game, &both)?;
        remove(&game, &old)?;
        std::fs::remove_dir(&dir)?;
        Ok(())
    }

    #[test]
    fn uses_the_letter_case_that_is_there() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-case-{}", std::process::id()));
        let game = plain(&dir);
        std::fs::create_dir_all(dir.join("BepInEx/Plugins"))?;
        let path = |text: &str| RelPath::try_from(text.to_owned());
        put(&game, &path("bepinex/plugins/Mod/a.dll")?, b"1", false)?;
        put(&game, &path("BepInEx/PLUGINS/mod/A.dll")?, b"2", false)?;
        let there = std::fs::read(dir.join("BepInEx/Plugins/Mod/a.dll"))?;
        assert_eq!(there, b"2");
        assert_eq!(dir.read_dir()?.count(), 1);
        assert!(exists(&game, &path("BEPINEX/plugins/mod/a.dll")?));
        remove(&game, &path("bepinex/plugins/mod/a.dll")?)?;
        assert!(!dir.exists() || dir.read_dir()?.count() == 0);
        std::fs::create_dir_all(&dir)?;
        std::fs::remove_dir(&dir)?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn layers_never_change_the_game() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-layers-{}", std::process::id()));
        let game = plain(&dir.join("game"));
        let both = Tree {
            own: dir.join("own"),
            below: Some(game.own.clone()),
        };
        let path = |text: &str| RelPath::try_from(text.to_owned());
        let (ini, dll, vr) = (
            path("Data/a.ini")?,
            path("data/Mods/m.dll")?,
            path("Data/VR")?,
        );
        let plugin = path("Data/VR/x.dll")?;
        put(&game, &ini, b"old", false)?;
        put(&game, &plugin, b"vr", false)?;
        std::fs::create_dir_all(&both.own)?;

        put(&both, &ini, b"new", false)?;
        put(&both, &dll, b"mod", false)?;
        set_aside(&both, &vr)?;
        assert_eq!(bytes(&both, &ini)?, Some(b"new".to_vec()));
        assert_eq!(bytes(&game, &ini)?, Some(b"old".to_vec()));
        assert!(
            both.own.join("Data/Mods/m.dll").exists(),
            "in the game's letter case"
        );
        assert!(!is_there(&both, &vr)? && is_aside(&both, &vr)? && is_there(&game, &vr)?);
        assert_eq!(bytes(&both, &plugin)?, None);
        assert_eq!(aside_bytes(&both, &vr, &plugin)?, Some(b"vr".to_vec()));

        put_back(&both, &vr)?;
        assert_eq!(bytes(&both, &plugin)?, Some(b"vr".to_vec()));
        remove(&both, &dll)?;
        put(&both, &ini, b"old", false)?;
        remove(&both, &plugin)?;
        assert_eq!(both.own.read_dir()?.count(), 0, "nothing left over");
        assert_eq!(bytes(&game, &plugin)?, Some(b"vr".to_vec()));
        // Something can go where the game deleted a folder.
        set_aside(&both, &vr)?;
        put(&both, &plugin, b"mod", false)?;
        assert_eq!(bytes(&both, &plugin)?, Some(b"mod".to_vec()));
        Ok(std::fs::remove_dir_all(&dir)?)
    }

    #[test]
    fn keeps_the_letter_case_of_whats_aside() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let game = plain(dir.path());
        let path = |text: &str| RelPath::try_from(text.to_owned());
        put(&game, &path("Data/Intro.bik")?, b"film", false)?;
        let other = path("data/intro.BIK")?;
        set_aside(&game, &other)?;
        assert!(!is_there(&game, &other)? && is_aside(&game, &other)?);
        assert_eq!(aside_bytes(&game, &other, &other)?, Some(b"film".to_vec()));
        put_back(&game, &other)?;
        assert!(dir.path().join("Data/Intro.bik").exists());
        Ok(())
    }
}
