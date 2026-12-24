//! The player's own name for a list of mods: a game's, like `stage-tour`, or a set's.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: something that could be one part of a package name, so it's a safe file name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ListName(String);

impl TryFrom<String> for ListName {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if is_part(&text) {
            Ok(Self(text))
        } else {
            bail!("{text:?} can't name a list; use something like stage-tour")
        }
    }
}

impl From<ListName> for String {
    fn from(name: ListName) -> Self {
        name.0
    }
}

impl fmt::Display for ListName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
