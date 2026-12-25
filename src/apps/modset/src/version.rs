//! One exact version of a package, for whatever requires it to stay with.

use crate::git_object::ObjectId;
use crate::lock::Locked;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    /// For one in a git repo.
    Commit(ObjectId),
    /// For one in a GitHub release: its tag.
    Release(Tag),
}

/// Invariant: a plain name, that can go in a link as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag(String);

impl TryFrom<String> for Tag {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-+".contains(c);
        if !text.is_empty() && text.chars().all(plain) && !text.starts_with('.') {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't the name of a release")
        }
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Commit(commit) => write!(f, "{commit}"),
            Self::Release(tag) => write!(f, "{tag}"),
        }
    }
}

/// What `at` means for that package.
pub fn read(id: &PackageId, at: String) -> Result<Version> {
    match id {
        PackageId::Git(_) => {
            let commit = at.try_into();
            Ok(Version::Commit(commit.context(
                "for a git repo, at is a commit, with all 40 digits",
            )?))
        }
        PackageId::GitHub(_) => Ok(Version::Release(at.try_into()?)),
        PackageId::Link(_) | PackageId::Set(_) | PackageId::GameIn(_) => {
            bail!("{id} has no versions, so it can't have at")
        }
    }
}

/// Whether that's what was picked.
pub fn is_at(locked: &Locked, version: &Version) -> bool {
    match version {
        Version::Commit(commit) => locked.commit.as_ref() == Some(commit),
        Version::Release(tag) => locked.release.as_ref() == Some(&tag.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depends_on_where_it_is() -> Result<()> {
        let read = |id: &str, at: &str| read(&id.to_owned().try_into()?, at.to_owned());
        let commit = "a".repeat(40);
        let git = "git+https://a.b/c#d";
        assert!(matches!(read(git, &commit)?, Version::Commit(_)));
        assert!(matches!(read("github:a/b", "v1.0")?, Version::Release(_)));
        for (id, at) in [
            (git, "abc123"),
            ("github:a/b", ""),
            ("github:a/b", "../x"),
            ("https://a.b/c.zip", "1"),
            ("set:x", "1"),
        ] {
            assert!(read(id, at).is_err(), "{id} {at}");
        }
        Ok(())
    }
}
