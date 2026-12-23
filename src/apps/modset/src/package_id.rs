//! A package's name, `owner/name`, like a GitHub repository.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: not `steam/…`, which names a game, and two parts of lowercase letters, digits, `-`, `_` and `.`, neither starting
/// with a dot, so an ID is always a safe relative path and URL.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct PackageId(String);

impl TryFrom<String> for PackageId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match text.split_once('/') {
            Some((owner, name)) if owner != "steam" && is_part(owner) && is_part(name) => {
                Ok(Self(text))
            }
            Some(_) | None => bail!("{text:?} isn't a package name like owner/name (lowercase)"),
        }
    }
}

impl From<PackageId> for String {
    fn from(id: PackageId) -> Self {
        id.0
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn is_part(part: &str) -> bool {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.');
    !part.is_empty() && !part.starts_with('.') && part.chars().all(ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_owner_slash_name() {
        let ok = |s: &str| PackageId::try_from(s.to_owned()).is_ok();
        assert!(ok("btrepp/stage-tour-random-song"));
        for bad in [
            "name", "a/b/c", "../x", "a/..", "/x", "x/", "A/b", "steam/1",
        ] {
            assert!(!ok(bad), "{bad}");
        }
    }
}
