//! The files that a package in a git repo installs.

use crate::archive::Picked;
use crate::content::Content;
use crate::definition;
use crate::git::{self, Repo};
use crate::git_folder::GitFolder;
use crate::git_object::{Entry, Mode, ObjectId};
use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// What git keeps instead of a file that's in its large file storage.
const LFS: &[u8] = b"version https://git-lfs.github.com/spec/";

pub fn pick(
    package: &GitFolder,
    commit: &ObjectId,
    files: &BTreeMap<RelPath, RelPath>,
) -> Result<Vec<Picked>> {
    let read = || {
        let repo = Repo::new(package.repo());
        let top = git::folder(&repo, package, commit)?;
        let mut picked = Vec::new();
        for (from, to) in files {
            for (path, entry) in files_under(&repo, &top, from)? {
                let dest = relocate(&path, from, to).filter(|dest| !dest.as_str().is_empty());
                let Some(dest) = dest else {
                    bail!("{from} is a file, so it needs a file name in the game folder");
                };
                let bytes = file(&repo, &entry).with_context(|| path.to_string())?;
                picked.push(Picked {
                    path: dest,
                    content: Content::Here(bytes),
                    executable: entry.mode == Mode::Program,
                });
            }
        }
        Ok(picked)
    };
    read().with_context(|| format!("reading {package} at {commit}"))
}

/// `path` itself if it's a file, else every file in it, except the one that says what it is.
fn files_under(repo: &Repo, top: &ObjectId, path: &RelPath) -> Result<Vec<(RelPath, Entry)>> {
    let start = git::find(repo, top, path)?;
    let (mut files, mut todo) = (Vec::new(), vec![(path.clone(), start)]);
    while let Some((path, entry)) = todo.pop() {
        if entry.mode != Mode::Folder {
            files.push((path, entry));
            continue;
        }
        for (name, entry) in git::entries(repo, &entry.id)? {
            let child = if path.as_str().is_empty() {
                name
            } else {
                format!("{path}/{name}")
            };
            todo.push((RelPath::try_from(child)?, entry));
        }
    }
    files.retain(|(path, _)| definition::called(path.as_str()).is_none());
    Ok(files)
}

fn file(repo: &Repo, entry: &Entry) -> Result<Vec<u8>> {
    if entry.mode == Mode::Other {
        bail!("it's a link or a submodule, which can't be installed");
    }
    let bytes = git::file(repo, &entry.id)?;
    if bytes.starts_with(LFS) {
        bail!("it's in Git LFS, which modset can't read: put the package in an archive instead");
    }
    Ok(bytes)
}
