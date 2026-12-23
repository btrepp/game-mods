//! The player's own name for a game: what its list is called, like `stage-tour`.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use std::fmt;

/// Invariant: something that could be one part of a package name, so it's a safe file name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GameId(String);

impl TryFrom<String> for GameId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if is_part(&text) {
            Ok(Self(text))
        } else {
            bail!("{text:?} can't name a game's list; use something like stage-tour")
        }
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
