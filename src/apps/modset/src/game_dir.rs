//! Reading and changing files in a game folder, or another place that mods install to.

use crate::rel_path::{RelPath, fold};
use anyhow::{Context, Result, bail};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn exists(game: &Path, path: &RelPath) -> bool {
    real(game, path).exists()
}

/// Its contents, or `None` if it isn't there.
pub fn read(game: &Path, path: &RelPath) -> Result<Option<Vec<u8>>> {
    match std::fs::read(inside(game, path)?) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {path}")),
    }
}

pub fn write(game: &Path, path: &RelPath, bytes: &[u8], executable: bool) -> Result<()> {
    let file = inside(game, path)?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    replace(&file, bytes, executable).with_context(|| format!("writing {path}"))
}

/// Deletes the file, then any folders that leaves empty.
pub fn remove(game: &Path, path: &RelPath) -> Result<()> {
    let file = inside(game, path)?;
    std::fs::remove_file(&file).with_context(|| format!("removing {path}"))?;
    for dir in file.ancestors().skip(1).take_while(|dir| *dir != game) {
        if std::fs::remove_dir(dir).is_err() {
            break; // not empty
        }
    }
    Ok(())
}

pub fn is_there(game: &Path, path: &RelPath) -> Result<bool> {
    Ok(inside(game, path)?.exists())
}

pub fn is_aside(game: &Path, path: &RelPath) -> Result<bool> {
    Ok(aside(&inside(game, path)?).exists())
}

/// Renames the game's own file or folder, so that the game doesn't find it. What's there is newer
/// than what's aside already, if Steam brought it back.
pub fn set_aside(game: &Path, path: &RelPath) -> Result<()> {
    let from = inside(game, path)?;
    move_all(&from, &aside(&from), true).with_context(|| format!("moving {path} out of the way"))
}

pub fn put_back(game: &Path, path: &RelPath) -> Result<()> {
    let to = inside(game, path)?;
    move_all(&aside(&to), &to, false).with_context(|| format!("putting {path} back"))
}

/// A file in a folder that's aside, or that file itself.
pub fn read_aside(game: &Path, folder: &RelPath, file: &RelPath) -> Result<Option<Vec<u8>>> {
    let away = RelPath::try_from(format!("{folder}{ASIDE}"))?;
    let names = file
        .as_str()
        .split('/')
        .skip(folder.as_str().split('/').count());
    let rest: Vec<&str> = names.collect();
    let file = match rest.as_slice() {
        [] => away,
        rest => RelPath::try_from(format!("{away}/{}", rest.join("/")))?,
    };
    read(game, &file)
}

const ASIDE: &str = ".modset-off";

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

/// Swaps the whole file in at once, so an interrupted write never leaves half of it.
pub fn replace(file: &Path, bytes: &[u8], executable: bool) -> Result<()> {
    let mut temp = file.as_os_str().to_owned();
    temp.push(".modset-tmp");
    std::fs::write(&temp, bytes)?;
    if executable {
        make_executable(Path::new(&temp))?;
    }
    std::fs::rename(&temp, file)?;
    Ok(())
}

/// `path` in the game folder, refusing one that a symlink takes elsewhere.
fn inside(game: &Path, path: &RelPath) -> Result<PathBuf> {
    let file = real(game, path);
    let linked = file
        .ancestors()
        .take_while(|p| *p != game)
        .any(|p| p.symlink_metadata().is_ok_and(|m| m.is_symlink()));
    if linked {
        bail!("{path} goes through a symlink; not touching it")
    } else {
        Ok(file)
    }
}

/// Where it is, or would go. What's there already keeps its letter case, or Linux would have a second
/// folder that the game never looks in.
fn real(game: &Path, path: &RelPath) -> PathBuf {
    path.as_str()
        .split('/')
        .fold(game.to_owned(), |dir, name| match named(&dir, name) {
            Some(there) => there,
            None => dir.join(name),
        })
}

/// What's in `dir` by that name, or else by that name in other letter case.
fn named(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.symlink_metadata().is_ok() {
        return Some(exact);
    }
    let same = |entry: &std::fs::DirEntry| {
        let there = entry.file_name();
        there
            .to_str()
            .is_some_and(|there| fold(there) == fold(name))
    };
    let entries = dir.read_dir().ok()?.flatten().filter(same);
    entries.map(|entry| entry.path()).min()
}

#[cfg(unix)]
fn make_executable(file: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(std::fs::set_permissions(
        file,
        std::fs::Permissions::from_mode(0o755),
    )?)
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_newest_back() -> Result<()> {
        let game = std::env::temp_dir().join(format!("modset-hide-{}", std::process::id()));
        let path = |text: &str| RelPath::try_from(text.to_owned());
        let (folder, both, old) = (path("x")?, path("x/both")?, path("x/deep/old")?);
        let text =
            |file| read(&game, file).map(|b| b.map(|b| String::from_utf8_lossy(&b).into_owned()));
        write(&game, &both, b"old", false)?;
        write(&game, &old, b"old", false)?;
        set_aside(&game, &folder)?;
        assert!(!is_there(&game, &folder)? && is_aside(&game, &folder)?);
        assert_eq!(read_aside(&game, &folder, &old)?, Some(b"old".to_vec()));
        // Steam brings one back, before modset runs again and after.
        write(&game, &both, b"new", false)?;
        set_aside(&game, &folder)?;
        assert_eq!(read_aside(&game, &folder, &both)?, Some(b"new".to_vec()));
        write(&game, &both, b"newer", false)?;
        put_back(&game, &folder)?;
        assert_eq!(text(&both)?.as_deref(), Some("newer"));
        assert_eq!(text(&old)?.as_deref(), Some("old"));
        assert!(!is_aside(&game, &folder)?);
        remove(&game, &both)?;
        remove(&game, &old)?;
        std::fs::remove_dir(&game)?;
        Ok(())
    }

    #[test]
    fn uses_the_letter_case_that_is_there() -> Result<()> {
        let game = std::env::temp_dir().join(format!("modset-case-{}", std::process::id()));
        std::fs::create_dir_all(game.join("BepInEx/Plugins"))?;
        let path = |text: &str| RelPath::try_from(text.to_owned());
        write(&game, &path("bepinex/plugins/Mod/a.dll")?, b"1", false)?;
        write(&game, &path("BepInEx/PLUGINS/mod/A.dll")?, b"2", false)?;
        let there = std::fs::read(game.join("BepInEx/Plugins/Mod/a.dll"))?;
        assert_eq!(there, b"2");
        assert_eq!(game.read_dir()?.count(), 1);
        assert!(exists(&game, &path("BEPINEX/plugins/mod/a.dll")?));
        remove(&game, &path("bepinex/plugins/mod/a.dll")?)?;
        assert!(!game.exists() || game.read_dir()?.count() == 0);
        std::fs::create_dir_all(&game)?;
        std::fs::remove_dir(&game)?;
        Ok(())
    }
}
