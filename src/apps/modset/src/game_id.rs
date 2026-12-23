//! A game's name in the index, `game/name`, whichever store it came from.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use std::fmt;

/// Invariant: `game/` and one part that a package name could have.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GameId(String);

impl TryFrom<String> for GameId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match text.strip_prefix("game/") {
            Some(name) if is_part(name) => Ok(Self(text)),
            Some(_) | None => bail!("{text:?} isn't a game name like game/stage-tour (lowercase)"),
        }
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
