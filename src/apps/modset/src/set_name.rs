//! The player's own name for a set of mods, like `stage-tour`.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: something that could be one part of a package name, so it's a safe file name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct SetName(String);

impl TryFrom<String> for SetName {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if is_part(&text) {
            Ok(Self(text))
        } else {
            bail!("{text:?} can't name a set of mods; use something like stage-tour")
        }
    }
}

impl From<SetName> for String {
    fn from(name: SetName) -> Self {
        name.0
    }
}

impl fmt::Display for SetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
