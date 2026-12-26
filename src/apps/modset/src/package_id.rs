//! A package's name, which is just where it comes from. There's no central list, and no host
//! is assumed.

use crate::git_folder::{self, GitFolder};
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

const GIT: &str = "git+";
const SET: &str = "set:";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum PackageId {
    /// `git+https://…#folder`: that folder of a repo.
    Git(GitFolder),
    /// `set:<name>`: the player's own, in `sets/<name>.toml`.
    Set(SetName),
    /// The game that a mod's package has with it. Nobody writes this: they only write the address.
    GameIn(Box<PackageId>),
}

/// Where the package is, as people write it.
pub fn address(id: &PackageId) -> &PackageId {
    match id {
        PackageId::GameIn(package) => package,
        PackageId::Git(_) | PackageId::Set(_) => id,
    }
}

impl TryFrom<String> for PackageId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if let Some(rest) = text.strip_prefix(GIT) {
            return Ok(Self::Git(
                rest.try_into().with_context(|| format!("{text:?}"))?,
            ));
        }
        if let Some(name) = text.strip_prefix(SET) {
            return Ok(Self::Set(name.to_owned().try_into()?));
        }
        bail!(
            "{text:?} doesn't say where it is: it should be a folder in a git repo, like git+https://github.com/owner/repo#folder"
        )
    }
}

impl From<PackageId> for String {
    fn from(id: PackageId) -> Self {
        id.to_string()
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(folder) => write!(f, "{GIT}{folder}"),
            Self::Set(name) => write!(f, "{SET}{name}"),
            Self::GameIn(package) => write!(f, "{package} (its game)"),
        }
    }
}

/// A short name for it, to use within a file.
pub fn short(id: &PackageId) -> String {
    match id {
        PackageId::Git(folder) => git_folder::short(folder).to_owned(),
        PackageId::Set(name) => name.to_string(),
        PackageId::GameIn(package) => short(package),
    }
}

/// Safe as one part of a path or URL.
pub fn is_part(part: &str) -> bool {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    !part.is_empty() && !part.starts_with('.') && part.chars().all(ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_says_where_it_is() -> Result<()> {
        let name = |s: &str| PackageId::try_from(s.to_owned());
        assert_eq!(
            name("git+https://example.com/A/b#Dir")?.to_string(),
            "git+https://example.com/A/b#Dir"
        );
        for bad in [
            "git+http://example.com/a",
            "git+ssh://example.com/a",
            "name",
            "owner/repo",
            "github:a/b",
            "set:../x",
            "https://example.com/a.zip",
        ] {
            assert!(name(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
