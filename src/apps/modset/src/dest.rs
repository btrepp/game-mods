//! Where a file goes: in the game folder, or in the player's app data, where many
//! Windows games keep settings.

use crate::rel_path::{self, RelPath, relocate};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt;

/// Windows' own names for them. Under Proton they're in the game's prefix.
const LOCAL_APP_DATA: &str = "%LOCALAPPDATA%";
const ROAMING_APP_DATA: &str = "%APPDATA%";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
    Game,
    LocalAppData,
    AppData,
}

/// Written `BepInEx/x.cfg`, or `%LOCALAPPDATA%/Game/x.ini`.
///
/// Invariant: two that only differ in letter case are equal, as they're the same file to Windows.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Dest {
    pub root: Root,
    pub path: RelPath,
}

impl Ord for Dest {
    fn cmp(&self, other: &Self) -> Ordering {
        let folded = |dest: &Self| (dest.root, rel_path::fold(dest.path.as_str()));
        folded(self).cmp(&folded(other))
    }
}

impl PartialOrd for Dest {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Dest {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Dest {}

/// What a package means by `path`, if its own start in `home`.
pub fn resolve(path: &RelPath, home: &RelPath) -> Result<Dest> {
    if path.as_str().starts_with('%') {
        return path.to_string().try_into();
    }
    let path = relocate(path, &RelPath::folder(), home).context("not a folder")?;
    path.to_string().try_into()
}

impl TryFrom<String> for Dest {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match text.split_once('/') {
            Some((LOCAL_APP_DATA, path)) => Ok(Self {
                root: Root::LocalAppData,
                path: path.to_owned().try_into()?,
            }),
            Some((ROAMING_APP_DATA, path)) => Ok(Self {
                root: Root::AppData,
                path: path.to_owned().try_into()?,
            }),
            None | Some(_) if text.starts_with('%') => {
                bail!("{text:?} isn't in the game folder, {LOCAL_APP_DATA}/ or {ROAMING_APP_DATA}/")
            }
            None | Some(_) => Ok(Self {
                root: Root::Game,
                path: text.try_into()?,
            }),
        }
    }
}

impl From<Dest> for String {
    fn from(dest: Dest) -> Self {
        dest.to_string()
    }
}

impl fmt::Display for Dest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.root {
            Root::Game => self.path.fmt(f),
            Root::LocalAppData => write!(f, "{LOCAL_APP_DATA}/{}", self.path),
            Root::AppData => write!(f, "{ROAMING_APP_DATA}/{}", self.path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_as_written() -> Result<()> {
        for text in ["a/b.cfg", "%LOCALAPPDATA%/Game/x.ini", "%APPDATA%/x"] {
            assert_eq!(Dest::try_from(text.to_owned())?.to_string(), text);
        }
        for bad in ["%TEMP%/x", "%LOCALAPPDATA%", "%LOCALAPPDATA%/../x", "../x"] {
            assert!(Dest::try_from(bad.to_owned()).is_err(), "{bad}");
        }
        Ok(())
    }

    #[test]
    fn letter_case_does_not_matter() -> Result<()> {
        let dest = |text: &str| Dest::try_from(text.to_owned());
        assert_eq!(
            dest("BepInEx/Plugins/a.dll")?,
            dest("bepinex/plugins/A.dll")?
        );
        assert_ne!(dest("a.dll")?, dest("b.dll")?);
        assert_ne!(dest("a.ini")?, dest("%LOCALAPPDATA%/a.ini")?);
        Ok(())
    }

    #[test]
    fn a_home_is_only_for_the_game_folder() -> Result<()> {
        let resolved = |path: &str, home: &str| -> Result<String> {
            let (path, home) = (path.to_owned().try_into()?, home.to_owned().try_into()?);
            Ok(resolve(&path, &home)?.to_string())
        };
        assert_eq!(resolved("a.dll", "Game/Win64")?, "Game/Win64/a.dll");
        assert_eq!(resolved("a.dll", ".")?, "a.dll");
        assert_eq!(resolved(".", "Game")?, "Game");
        assert_eq!(resolved("%APPDATA%/a", "Game")?, "%APPDATA%/a");
        assert!(resolved("%EXE_DIR%/a", "Game").is_err());
        Ok(())
    }
}
