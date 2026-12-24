//! A word that packages can be grouped by, like `loader`.

use anyhow::{Result, bail};
use serde::Deserialize;
use std::fmt;

/// Invariant: lowercase letters, digits and `-`, so there's one way to write each.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Tag(String);

impl TryFrom<String> for Tag {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if text.is_empty() || !text.chars().all(ok) {
            bail!("the tag {text:?} should only have lowercase letters, digits and -");
        }
        Ok(Self(text))
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
