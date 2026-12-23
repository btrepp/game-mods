//! A link to a file.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: `https://…`, or `file:///…` for a file on this computer. No plain `http`, and
/// no `#`, which would never reach the server.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Link(String);

impl Link {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Link {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let scheme = text.starts_with("https://") || text.starts_with("file:///");
        if scheme && !text.contains('#') {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't an https:// or file:/// link")
        }
    }
}

impl From<Link> for String {
    fn from(link: Link) -> Self {
        link.0
    }
}

impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
