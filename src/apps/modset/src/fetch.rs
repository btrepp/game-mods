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
use crate::shipped_lock;
use crate::unpack::Archive;
use crate::version::{self, Version, Want};
use anyhow::{Context, Result, bail};
use std::path::Path;

/// `config` is the folder with the player's files. `picks` are from before, and stay unless
/// something else is wanted.
pub fn package(
    id: &PackageId,
    want: &Want,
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
            download(id, from, want, picks)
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
    want: &Want,
    picks: &[Locked],
) -> Result<Fetched> {
    let place = from.unwrap_or(id);
    let before = lock::get(picks, id).filter(|l| l.from.as_ref() == from);
    let same = match (want, from) {
        (Want::At(version), _) => before.filter(|l| version::is_at(l, version)),
        // What a mod was made with isn't about another place that the player gets it from.
        (Want::Locked(locked), None) => Some(&**locked),
        (Want::Unsaid, None) if before.is_none() => bail!(
            "what requires it has no {} that says which version. If that's a mod of yours, run `modset lock` on its folder",
            shipped_lock::NAME
        ),
        (Want::Locked(_) | Want::Unsaid | Want::Newest, _) => before,
    };
    let (locked, got) = match same {
        Some(locked) => (locked.clone(), again(place, locked)?),
        None => pick(id, from, want)?,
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
fn pick(id: &PackageId, from: Option<&PackageId>, want: &Want) -> Result<(Locked, Got)> {
    let at = match want {
        Want::At(version) => Some(version),
        Want::Newest | Want::Locked(_) | Want::Unsaid => None,
    };
    let place = from.unwrap_or(id);
    let locked = |release, date, commit, url: &Link, bytes: &[u8]| Locked {
        name: id.clone(),
        from: from.cloned(),
        release,
        date,
        commit,
        url: url.clone(),
        sha256: digest::of(bytes),
    };
    match place {
        PackageId::GitHub(repo) => {
            let Found { release, url, date } = match at {
                Some(Version::Release(tag)) => github::at(repo, tag)?,
                Some(Version::Commit(_)) => {
                    bail!("at is a commit, but for this it's the tag of a release")
                }
                None => github::newest(repo)?,
            };
            let bytes = download::newest(&url)?;
            let locked = locked(Some(release), date, None, &url, &bytes);
            Ok((locked, Got::Download(bytes, File::Mod)))
        }
        PackageId::Git(folder) => {
            let commit = match at {
                Some(Version::Commit(commit)) => commit.clone(),
                Some(Version::Release(_)) => {
                    bail!("for a git repo, at is a commit, with all 40 digits")
                }
                None => git::newest(folder)?,
            };
            say!("  reading {place}");
            let files = git::definition(folder, &commit)?;
            let all: Vec<u8> = files.iter().flat_map(|(_, file)| file.clone()).collect();
            let date = Some(git::date(folder, &commit)?);
            let locked = locked(None, date, Some(commit), folder.repo(), &all);
            Ok((locked, Got::InGit(files)))
        }
        PackageId::Link(url) => {
            if at.is_some() {
                bail!("a link has no versions, so at can only be \"newest\"");
            }
            let bytes = download::newest(url)?;
            let locked = locked(None, None, None, url, &bytes);
            Ok((locked, Got::Download(bytes, alone(url))))
        }
        PackageId::Set(_) | PackageId::GameIn(_) => bail!("{place} isn't a download"),
    }
}
