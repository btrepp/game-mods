//! A Steam app ID.

use anyhow::{Context, Result};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AppId(pub u32);

impl TryFrom<String> for AppId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        text.parse()
            .map(Self)
            .with_context(|| format!("{text:?} isn't a Steam app ID"))
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "steam/{}", self.0)
    }
}
