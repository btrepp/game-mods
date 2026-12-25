//! Gets a package: the locked download if there is one, else the newest; or what the
//! set says to use instead.

use crate::archive;
use crate::choice::PackagePlace;
use crate::config;
use crate::definition::{self, Definition, File};
use crate::digest;
use crate::download;
use crate::folder;
use crate::git;
use crate::github::{self, Found};
use crate::link::Link;
use crate::lock::{self, Locked};
use crate::manifest::{self, Fetched, Origin, OwnArchive, OwnFiles};
use crate::package_id::PackageId;
use crate::unpack::Archive;
use crate::version::{self, Version};
use anyhow::{Context, Result, bail};
use std::path::Path;

/// `config` is the folder with the player's files. `at` is about the package's own address, so it doesn't count
/// if the set gets it elsewhere.
pub fn package(
    id: &PackageId,
    at: Option<&Version>,
    place: Option<&PackagePlace>,
    picks: &[Locked],
    config: &Path,
) -> Result<Fetched> {
    let from = match place {
        Some(PackagePlace::Folder(path)) => return folder::package(path),
        Some(PackagePlace::Package(from)) => Some(from),
        None => None,
    };
    match from.unwrap_or(id) {
        PackageId::Set(name) => Ok(Fetched {
            package: config::set(config, name)?,
            game: None,
        }),
        PackageId::GitHub(_) | PackageId::Git(_) | PackageId::Link(_) | PackageId::GameIn(_) => {
            download(id, from, at.filter(|_| from.is_none()), picks)
        }
    }
}

/// What came of it, and what it is if that isn't in its name.
enum Got {
    Download(Vec<u8>, File),
    /// The files in a git repo that say what the package is.
    InGit(Vec<(File, Vec<u8>)>),
}

/// `from` is what the set says to use instead.
fn download(
    id: &PackageId,
    from: Option<&PackageId>,
    at: Option<&Version>,
    picks: &[Locked],
) -> Result<Fetched> {
    let place = from.unwrap_or(id);
    let fits = |l: &&Locked| l.from.as_ref() == from && at.is_none_or(|at| version::is_at(l, at));
    let (locked, got) = match lock::get(picks, id).filter(fits) {
        Some(locked) => (locked.clone(), again(place, locked)?),
        None => pick(id, from, at)?,
    };
    let (definition, files) = open(place, &locked, got).with_context(|| {
        format!(
            "{}, which may be too old or new for this modset: try updating the set and modset",
            locked.url
        )
    })?;
    let origin = Origin::Download {
        locked: Box::new(locked),
        files,
    };
    Ok(manifest::fetched(definition, origin))
}

fn open(place: &PackageId, locked: &Locked, got: Got) -> Result<(Definition, OwnFiles)> {
    match got {
        Got::InGit(files) => {
            let own = match (place, &locked.commit) {
                (PackageId::Git(folder), Some(commit)) => {
                    OwnFiles::Git(folder.clone(), commit.clone())
                }
                _ => OwnFiles::Nowhere,
            };
            Ok((definition::read(&files)?, own))
        }
        Got::Download(bytes, alone) => {
            let bytes = Archive::new(bytes);
            let opened = archive::open(&bytes, alone)?;
            let own = opened.root.map_or(OwnFiles::Nowhere, |root| {
                OwnFiles::Archive(OwnArchive { root, bytes })
            });
            Ok((opened.definition, own))
        }
    }
}

/// What was picked before.
fn again(place: &PackageId, locked: &Locked) -> Result<Got> {
    match (place, &locked.commit) {
        (PackageId::Git(folder), Some(commit)) => Ok(Got::InGit(git::definition(folder, commit)?)),
        _ => {
            let bytes = download::archive(&locked.url, &locked.sha256)?;
            Ok(Got::Download(bytes, alone(&locked.url)))
        }
    }
}

/// Which file a link goes to, if it's not to an archive.
fn alone(url: &Link) -> File {
    let name = url.as_str().rsplit('/').next();
    name.and_then(definition::called).unwrap_or(File::Mod)
}

/// That version, or else the newest.
fn pick(id: &PackageId, from: Option<&PackageId>, at: Option<&Version>) -> Result<(Locked, Got)> {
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
            let Found { release, url } = match at {
                Some(Version::Release(tag)) => github::at(repo, tag)?,
                Some(Version::Commit(_)) | None => github::newest(repo)?,
            };
            let bytes = download::newest(&url)?;
            let locked = locked(Some(release), None, &url, &bytes);
            Ok((locked, Got::Download(bytes, File::Mod)))
        }
        PackageId::Git(folder) => {
            let commit = match at {
                Some(Version::Commit(commit)) => commit.clone(),
                Some(Version::Release(_)) | None => git::newest(folder)?,
            };
            say!("  reading {place}");
            let files = git::definition(folder, &commit)?;
            let all: Vec<u8> = files.iter().flat_map(|(_, file)| file.clone()).collect();
            let locked = locked(None, Some(commit), folder.repo(), &all);
            Ok((locked, Got::InGit(files)))
        }
        PackageId::Link(url) => {
            let bytes = download::newest(url)?;
            let locked = locked(None, None, url, &bytes);
            Ok((locked, Got::Download(bytes, alone(url))))
        }
        PackageId::Set(_) | PackageId::GameIn(_) => bail!("{place} isn't a download"),
    }
}
