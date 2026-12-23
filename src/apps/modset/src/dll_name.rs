//! A Windows DLL's name, without `.dll`.

use crate::package_id::is_part;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::fmt;

/// Invariant: a plain name, so it's safe in a launch option.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct DllName(String);

impl TryFrom<String> for DllName {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if is_part(&text) && !text.to_lowercase().ends_with(".dll") {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't a DLL's name without .dll, like dinput8")
        }
    }
}

impl fmt::Display for DllName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
