//! Where a file goes: in the game folder, or in the player's local app data, where many
//! Windows games keep settings.

use crate::rel_path::RelPath;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Windows' own name for it. Under Proton it's in the game's prefix.
const LOCAL_APP_DATA: &str = "%LOCALAPPDATA%";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
    Game,
    LocalAppData,
}

/// Written `BepInEx/x.cfg`, or `%LOCALAPPDATA%/Game/x.ini`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Target {
    pub root: Root,
    pub path: RelPath,
}

impl TryFrom<String> for Target {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match text.split_once('/') {
            Some((LOCAL_APP_DATA, path)) => Ok(Self {
                root: Root::LocalAppData,
                path: path.to_owned().try_into()?,
            }),
            None | Some(_) if text.starts_with('%') => {
                bail!("{text:?} isn't in the game folder or {LOCAL_APP_DATA}/")
            }
            None | Some(_) => Ok(Self {
                root: Root::Game,
                path: text.try_into()?,
            }),
        }
    }
}

impl From<Target> for String {
    fn from(target: Target) -> Self {
        target.to_string()
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.root {
            Root::Game => self.path.fmt(f),
            Root::LocalAppData => write!(f, "{LOCAL_APP_DATA}/{}", self.path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_as_written() -> Result<()> {
        for text in ["a/b.cfg", "%LOCALAPPDATA%/Game/x.ini"] {
            assert_eq!(Target::try_from(text.to_owned())?.to_string(), text);
        }
        for bad in [
            "%APPDATA%/x",
            "%LOCALAPPDATA%",
            "%LOCALAPPDATA%/../x",
            "../x",
        ] {
            assert!(Target::try_from(bad.to_owned()).is_err(), "{bad}");
        }
        Ok(())
    }
}
