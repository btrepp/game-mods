//! Gets a package: the locked download if there is one, else the newest.

use crate::archive;
use crate::digest;
use crate::download;
use crate::github::{self, Found};
use crate::lock::{self, Lock, Locked};
use crate::manifest::{Origin, Package};
use crate::package_id::PackageId;
use anyhow::{Context, Result};

pub fn package(id: &PackageId, lock: &Lock) -> Result<Package> {
    let (locked, zip) = match lock::get(lock, id) {
        Some(locked) => (
            locked.clone(),
            download::archive(&locked.url, &locked.sha256)?,
        ),
        None => newest(id)?,
    };
    let archive = archive::open(&zip).with_context(|| locked.url.clone())?;
    Ok(Package {
        manifest: archive.manifest,
        origin: Origin::Download {
            locked,
            root: archive.root,
            zip,
        },
    })
}

fn newest(id: &PackageId) -> Result<(Locked, Vec<u8>)> {
    let (release, url) = match id {
        PackageId::GitHub(repo) => {
            let Found { release, url } = github::newest(repo)?;
            (Some(release), url)
        }
        PackageId::Link(url) => (None, url.clone()),
    };
    let zip = download::newest(&url)?;
    Ok((
        Locked {
            name: id.clone(),
            release,
            url,
            sha256: digest::of(&zip),
        },
        zip,
    ))
}
