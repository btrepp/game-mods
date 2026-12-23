//! A game on Steam, written `steam:4452700`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const PREFIX: &str = "steam:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct AppId(pub u32);

impl TryFrom<String> for AppId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let id = text.strip_prefix(PREFIX).and_then(|id| id.parse().ok());
        Ok(Self(id.with_context(|| {
            format!("{text:?} isn't a game like steam:4452700")
        })?))
    }
}

impl From<AppId> for String {
    fn from(app: AppId) -> Self {
        app.to_string()
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{PREFIX}{}", self.0)
    }
}
