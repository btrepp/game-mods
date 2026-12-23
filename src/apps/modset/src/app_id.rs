//! A Steam app ID, used as a table name in the config, so TOML gives it as text.

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct AppId(pub u32);

impl TryFrom<String> for AppId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        text.parse()
            .map(Self)
            .with_context(|| format!("{text:?} isn't a Steam app ID"))
    }
}
