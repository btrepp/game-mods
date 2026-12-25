//! Which version of a package to get.

use crate::git_object::ObjectId;
use crate::lock::Locked;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    /// Unless there's one from before to stay with.
    Newest,
    /// The one that the player says.
    At(Version),
    /// The one that a mod was made with, from its `modset.lock`.
    Locked(Box<Locked>),
    /// A mod requires it, but doesn't say.
    Unsaid,
}

/// One exact version, in a set's `[override]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    /// Of a git repo.
    Commit(ObjectId),
    /// A GitHub release.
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
            bail!("{text:?} isn't a commit or the tag of a release")
        }
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a player writes as `at`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum At {
    Newest,
    Exactly(Version),
}

impl TryFrom<String> for At {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text == "newest" {
            return Ok(Self::Newest);
        }
        Ok(Self::Exactly(match ObjectId::try_from(text.clone()) {
            Ok(commit) => Version::Commit(commit),
            Err(_) => Version::Release(text.try_into()?),
        }))
    }
}

pub fn want(at: &At) -> Want {
    match at {
        At::Newest => Want::Newest,
        At::Exactly(version) => Want::At(version.clone()),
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
    fn reads_what_players_write() -> Result<()> {
        let read = |at: &str| At::try_from(at.to_owned());
        assert_eq!(read("newest")?, At::Newest);
        let commit = read(&"a".repeat(40))?;
        assert!(matches!(commit, At::Exactly(Version::Commit(_))));
        assert!(matches!(read("v1.0")?, At::Exactly(Version::Release(_))));
        for bad in ["", "../x", "a b", "a/b"] {
            assert!(read(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
