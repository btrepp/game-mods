//! A game's name in the index, like `stage-tour`, whichever store it came from.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: something that could be one part of a package name, so it's a safe file name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct GameId(String);

impl TryFrom<String> for GameId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if is_part(&text) {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't a game name like stage-tour (lowercase)")
        }
    }
}

impl From<GameId> for String {
    fn from(id: GameId) -> Self {
        id.0
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
