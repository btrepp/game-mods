//! Gets a package: at the locked commit if there is one, else the newest; or what the set says to use instead.

use crate::choice::PackagePlace;
use crate::config;
use crate::definition;
use crate::folder;
use crate::git;
use crate::git_folder::GitFolder;
use crate::lock::{self, Locked};
use crate::manifest::{self, Fetched, Origin};
use crate::package_id::PackageId;
use crate::shipped_lock;
use crate::version::Want;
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
        PackageId::Git(folder) => {
            let locked = match before(id, from, want, picks)? {
                Some(locked) => locked.clone(),
                None => pick(id, from, folder, want)?,
            };
            read(folder, locked)
        }
        PackageId::GameIn(_) => bail!("it only comes with its mod"),
    }
}

/// The version that's known already, if that's what is wanted. `from` is what the set says to use instead.
fn before<'a>(
    id: &PackageId,
    from: Option<&PackageId>,
    want: &'a Want,
    picks: &'a [Locked],
) -> Result<Option<&'a Locked>> {
    let before = lock::get(picks, id).filter(|l| l.from.as_ref() == from);
    Ok(match (want, from) {
        (Want::At(commit), _) => before.filter(|l| l.commit == *commit),
        // What a mod was made with isn't about another place that the player gets it from.
        (Want::Locked(locked), None) => Some(&**locked),
        (Want::Unsaid, None) if before.is_none() => bail!(
            "what requires it has no {} that says which version. If that's a mod of yours, run `modset lock` on its folder",
            shipped_lock::NAME
        ),
        (Want::Locked(_) | Want::Unsaid | Want::Newest, _) => before,
    })
}

/// That version, or else the newest.
fn pick(
    id: &PackageId,
    from: Option<&PackageId>,
    folder: &GitFolder,
    want: &Want,
) -> Result<Locked> {
    say!("  reading {}", from.unwrap_or(id));
    let commit = match want {
        Want::At(commit) => commit.clone(),
        Want::Newest | Want::Locked(_) | Want::Unsaid => git::newest(folder)?,
    };
    Ok(Locked {
        name: id.clone(),
        from: from.cloned(),
        date: Some(git::date(folder, &commit)?),
        commit,
    })
}

fn read(folder: &GitFolder, locked: Locked) -> Result<Fetched> {
    let files = git::definition(folder, &locked.commit)?;
    let definition = definition::read(&files).with_context(|| {
        format!(
            "{folder} at {}, which may be too old or new for this modset: try updating the set and modset",
            locked.commit
        )
    })?;
    let origin = Origin::Git {
        folder: folder.clone(),
        locked: Box::new(locked),
    };
    Ok(manifest::fetched(definition, origin))
}
