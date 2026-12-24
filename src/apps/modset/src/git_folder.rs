//! A package that's a folder in a git repo, on any host.

use crate::link::Link;
use crate::package_id::is_part;
use crate::rel_path::RelPath;
use anyhow::{Result, bail};
use std::fmt;

/// `https://host/some/repo#folder`, in the repo's default branch, or without `#folder` if it's the
/// top of the repo.
///
/// Invariant: the repo is an `https://` link without a `/` at the end.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitFolder {
    repo: Link,
    folder: RelPath,
}

impl GitFolder {
    pub fn repo(&self) -> &Link {
        &self.repo
    }

    pub fn folder(&self) -> &RelPath {
        &self.folder
    }
}

impl TryFrom<&str> for GitFolder {
    type Error = anyhow::Error;
    fn try_from(text: &str) -> Result<Self> {
        let (repo, folder) = match text.split_once('#') {
            Some((repo, folder)) => (repo, folder.to_owned().try_into()?),
            None => (text, RelPath::folder()),
        };
        if !repo.starts_with("https://") || repo.contains('?') {
            bail!("it should be git+https://… and a repo's page, then # and a folder in it");
        }
        Ok(Self {
            repo: repo.trim_end_matches('/').to_owned().try_into()?,
            folder,
        })
    }
}

impl fmt::Display for GitFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.folder == RelPath::folder() {
            self.repo.fmt(f)
        } else {
            write!(f, "{}#{}", self.repo, self.folder)
        }
    }
}

/// The folder's name, or the repo's.
pub fn short(package: &GitFolder) -> &str {
    let path = if package.folder == RelPath::folder() {
        package.repo.as_str()
    } else {
        package.folder.as_str()
    };
    let name = path.rsplit('/').next().unwrap_or_default();
    let name = name.strip_suffix(".git").unwrap_or(name);
    if is_part(name) { name } else { "mod" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_and_has_a_name() -> Result<()> {
        for (text, name) in [
            ("https://gitlab.com/a/b/c#mods/Loader", "Loader"),
            ("https://example.com/song.git", "song"),
        ] {
            let folder: GitFolder = text.try_into()?;
            assert_eq!(folder.to_string(), text);
            assert_eq!(short(&folder), name);
        }
        for bad in [
            "http://x/y",
            "file:///x",
            "https://x/y#",
            "https://x/y#../z",
        ] {
            assert!(GitFolder::try_from(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
