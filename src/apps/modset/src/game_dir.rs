//! Reading and changing files in a game folder, or another place that mods install to.

use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
    let file = game.join(path.as_str());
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
