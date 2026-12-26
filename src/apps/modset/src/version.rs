//! Which version of a package to get.

use crate::git_object::ObjectId;
use crate::lock::Locked;
use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    /// Unless there's one from before to stay with.
    Newest,
    /// The one that the player says.
    At(ObjectId),
    /// The one that a mod was made with, from its `modset.lock`.
    Locked(Box<Locked>),
    /// A mod requires it, but doesn't say.
    Unsaid,
}

/// What a player writes as `at`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum At {
    Newest,
    Exactly(ObjectId),
}

impl TryFrom<String> for At {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text == "newest" {
            return Ok(Self::Newest);
        }
        let commit = text.try_into();
        let commit = commit.context("at is \"newest\" or a commit, with all 40 digits")?;
        Ok(Self::Exactly(commit))
    }
}

pub fn want(at: &At) -> Want {
    match at {
        At::Newest => Want::Newest,
        At::Exactly(commit) => Want::At(commit.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_players_write() -> Result<()> {
        let read = |at: &str| At::try_from(at.to_owned());
        assert_eq!(read("newest")?, At::Newest);
        assert!(matches!(read(&"a".repeat(40))?, At::Exactly(_)));
        for bad in ["", "v1.0", "abcdef1"] {
            assert!(read(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
