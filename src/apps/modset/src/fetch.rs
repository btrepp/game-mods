//! Gets a package: the locked download if there is one, else the newest; or what the
//! set says to use instead.

use crate::archive;
use crate::choice::PackagePlace;
use crate::config;
use crate::digest;
use crate::download;
use crate::folder;
use crate::git;
use crate::github::{self, Found};
use crate::link::Link;
use crate::lock::{self, Locked};
use crate::manifest::{Origin, OwnArchive, OwnFiles, Package};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::path::Path;

/// `config` is the folder with the player's files.
pub fn package(
    id: &PackageId,
    place: Option<&PackagePlace>,
    picks: &[Locked],
    config: &Path,
) -> Result<Package> {
    let from = match place {
        Some(PackagePlace::Folder(path)) => return folder::package(path),
        Some(PackagePlace::Package(from)) => Some(from),
        None => None,
    };
    match from.unwrap_or(id) {
        PackageId::Set(name) => config::set(config, name),
        PackageId::GitHub(_) | PackageId::Git(_) | PackageId::Link(_) => download(id, from, picks),
    }
}

/// `from` is what the set says to use instead.
fn download(id: &PackageId, from: Option<&PackageId>, picks: &[Locked]) -> Result<Package> {
    let (locked, bytes) = match lock::get(picks, id).filter(|l| l.from.as_ref() == from) {
        Some(locked) => (locked.clone(), again(from.unwrap_or(id), locked)?),
        None => newest(id, from)?,
    };
    let opened = archive::open(&bytes).with_context(|| locked.url.to_string())?;
    let files = match (opened.root, from.unwrap_or(id), &locked.commit) {
        (Some(root), ..) => OwnFiles::Archive(OwnArchive { root, bytes }),
        (None, PackageId::Git(folder), Some(commit)) => {
            OwnFiles::Git(folder.clone(), commit.clone())
        }
        (None, ..) => OwnFiles::Nowhere,
    };
    Ok(Package {
        manifest: opened.manifest,
        origin: Origin::Download {
            locked: Box::new(locked),
            files,
        },
    })
}

/// What was picked before.
fn again(place: &PackageId, locked: &Locked) -> Result<Vec<u8>> {
    match (place, &locked.commit) {
        (PackageId::Git(folder), Some(commit)) => {
            download::keep(&locked.sha256, place, || git::manifest(folder, commit))
        }
        _ => download::archive(&locked.url, &locked.sha256),
    }
}

fn newest(id: &PackageId, from: Option<&PackageId>) -> Result<(Locked, Vec<u8>)> {
    let place = from.unwrap_or(id);
    let locked = |release, commit, url: &Link, bytes: &[u8]| Locked {
        name: id.clone(),
        from: from.cloned(),
        release,
        commit,
        url: url.clone(),
        sha256: digest::of(bytes),
    };
    match place {
        PackageId::GitHub(repo) => {
            let Found { release, url } = github::newest(repo)?;
            let bytes = download::newest(&url)?;
            Ok((locked(Some(release), None, &url, &bytes), bytes))
        }
        PackageId::Git(folder) => {
            let commit = git::newest(folder)?;
            say!("  reading {place}");
            let bytes = git::manifest(folder, &commit)?;
            download::store(&bytes)?;
            Ok((locked(None, Some(commit), folder.repo(), &bytes), bytes))
        }
        PackageId::Link(url) => {
            let bytes = download::newest(url)?;
            Ok((locked(None, None, url, &bytes), bytes))
        }
        PackageId::Set(name) => bail!("{name} is a set here, not a download"),
    }
}
