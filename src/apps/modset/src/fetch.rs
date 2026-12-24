//! Gets a package: the locked download if there is one, else the newest; or what the
//! list says to use instead.

use crate::archive;
use crate::choice::PackagePlace;
use crate::config;
use crate::digest;
use crate::download;
use crate::folder;
use crate::github::{self, Found};
use crate::lock::{self, Locked};
use crate::manifest::{Origin, OwnArchive, Package};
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
        PackageId::GitHub(_) | PackageId::Link(_) => download(id, from, picks),
    }
}

/// `from` is what the list says to use instead.
fn download(id: &PackageId, from: Option<&PackageId>, picks: &[Locked]) -> Result<Package> {
    let (locked, bytes) = match lock::get(picks, id).filter(|l| l.from.as_ref() == from) {
        Some(locked) => (
            locked.clone(),
            download::archive(&locked.url, &locked.sha256)?,
        ),
        None => newest(id, from)?,
    };
    let opened = archive::open(&bytes).with_context(|| locked.url.to_string())?;
    Ok(Package {
        manifest: opened.manifest,
        origin: Origin::Download {
            locked: Box::new(locked),
            archive: opened.root.map(|root| OwnArchive { root, bytes }),
        },
    })
}

fn newest(id: &PackageId, from: Option<&PackageId>) -> Result<(Locked, Vec<u8>)> {
    let (release, url) = match from.unwrap_or(id) {
        PackageId::GitHub(repo) => {
            let Found { release, url } = github::newest(repo)?;
            (Some(release), url)
        }
        PackageId::Link(url) => (None, url.clone()),
        PackageId::Set(name) => bail!("{name} is a set here, not a download"),
    };
    let zip = download::newest(&url)?;
    Ok((
        Locked {
            name: id.clone(),
            from: from.cloned(),
            release,
            url,
            sha256: digest::of(&zip),
        },
        zip,
    ))
}
