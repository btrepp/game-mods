//! Replacing modset with a newer one.

use crate::channel::{self, Channel};
use crate::content;
use crate::game_dir::make_executable;
use crate::unpack::{self, Archive};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn run(channel: &Channel) -> Result<()> {
    let own = std::env::current_exe()?.canonicalize()?;
    let (url, archive) = channel::newest(channel)?;
    let new = program(&Archive::new(archive)).with_context(|| url.to_string())?;
    if std::fs::read(&own)? == new {
        say!("modset is already the newest from {}", channel.as_str());
        return Ok(());
    }
    replace(&own, &new).with_context(|| {
        format!(
            "modset is still the old one, in {}; if something else installed it, like nix, use that to update it",
            own.display()
        )
    })?;
    say!("modset is now the one from {url}");
    Ok(())
}

/// Whether it's the player's own copy, and not in a place like nix's, which only nix changes.
pub fn can_replace(own: &Path) -> bool {
    let coming = beside(own, "new");
    std::fs::write(&coming, "").is_ok() && std::fs::remove_file(&coming).is_ok()
}

fn program(archive: &Archive) -> Result<Vec<u8>> {
    let name = if cfg!(windows) {
        "modset.exe"
    } else {
        "modset"
    };
    let mut files = unpack::files(archive, &mut |file| Ok(file == name))?;
    match files.pop() {
        Some(file) => content::into_bytes(file.content),
        None => bail!("it doesn't have {name} in it"),
    }
}

/// Games start through modset, so one that doesn't work never takes its place.
fn replace(own: &Path, new: &[u8]) -> Result<()> {
    let (coming, old) = (beside(own, "new"), beside(own, "old"));
    std::fs::write(&coming, new)?;
    let ready = make_executable(&coming).and_then(|()| try_out(&coming));
    let moved = ready.and_then(|()| {
        // Windows doesn't let go of a program that's running, but it can have another name.
        if cfg!(windows) {
            std::fs::rename(own, &old)?;
        }
        Ok(std::fs::rename(&coming, own)?)
    });
    if moved.is_err() {
        if !own.exists() {
            std::fs::rename(&old, own)?;
        }
        std::fs::remove_file(&coming)?;
    }
    moved
}

fn try_out(program: &Path) -> Result<()> {
    let mut command = Command::new(program);
    let quiet = command
        .arg("help")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if quiet.status().context("the new one doesn't run")?.success() {
        Ok(())
    } else {
        bail!("the new one doesn't work here")
    }
}

/// Like `modset-new`, or `modset-new.exe`.
fn beside(own: &Path, what: &str) -> PathBuf {
    let mut name = own.file_stem().unwrap_or_default().to_owned();
    name.push(format!("-{what}"));
    let path = own.with_file_name(name);
    match own.extension() {
        Some(extension) => path.with_extension(extension),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_working_one_takes_its_place() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("modset-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let own = dir.join(if cfg!(windows) {
            "modset.exe"
        } else {
            "modset"
        });
        std::fs::write(&own, "old")?;
        assert!(replace(&own, b"not a program").is_err());
        assert_eq!(std::fs::read(&own)?, b"old");
        assert_eq!(dir.read_dir()?.count(), 1, "nothing left behind");
        // These tests are a program that runs, and `help` is none of them.
        let new = std::fs::read(std::env::current_exe()?)?;
        replace(&own, &new)?;
        assert!(std::fs::read(&own)? == new);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
