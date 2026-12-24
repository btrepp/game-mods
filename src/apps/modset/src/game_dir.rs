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
