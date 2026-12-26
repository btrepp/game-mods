//! Replacing modset with a newer one.

use crate::channel::{self, Channel, Newest};
use crate::content;
use crate::digest::{self, Digest};
use crate::dirs;
use crate::download;
use crate::game_dir::{self, make_executable};
use crate::link::Link;
use crate::unpack::{self, Archive};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Whether it's another one now.
pub fn run(channel: &Channel) -> Result<bool> {
    let own = std::env::current_exe()?.canonicalize()?;
    let same = || say!("modset is already the newest from {}", channel.as_str());
    let url = match channel::newest(channel)? {
        Newest::Release(url) if known()? == Some(from(&url, &std::fs::read(&own)?)) => {
            same();
            return Ok(false);
        }
        Newest::Release(url) | Newest::File(url) => url,
    };
    let archive = download::newest(&url)?;
    let new = program(&Archive::new(archive)).with_context(|| url.to_string())?;
    if std::fs::read(&own)? == new {
        remember(&from(&url, &new))?;
        same();
        return Ok(false);
    }
    replace(&own, &new).with_context(|| {
        format!(
            "modset is still the old one, in {}; if something else installed it, like nix, use that to update it",
            own.display()
        )
    })?;
    say!("modset is now the one from {url}");
    remember(&from(&url, &new))?;
    Ok(true)
}

/// Which download a program came from, to not get that again only to see that it's the same.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
struct From {
    url: Link,
    /// The program itself, as something else can put another in its place.
    sha256: Digest,
}

fn from(url: &Link, program: &[u8]) -> From {
    From {
        url: url.clone(),
        sha256: digest::of(program),
    }
}

/// `None` if there's no telling, which only takes another download.
fn known() -> Result<Option<From>> {
    let text = std::fs::read(note()?).ok();
    Ok(text.and_then(|text| serde_json::from_slice(&text).ok()))
}

fn remember(from: &From) -> Result<()> {
    let note = note()?;
    std::fs::create_dir_all(note.parent().context("no folder for it")?)?;
    game_dir::replace(&note, serde_json::to_vec_pretty(from)?)
}

fn note() -> Result<PathBuf> {
    let games = dirs::state()?;
    let dir = games.parent().context("no folder for modset's records")?;
    Ok(dir.join("self-update.json"))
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
