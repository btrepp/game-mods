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

/// The folder with the game's program, which the game's package gives.
const EXE_DIR: &str = "%EXE_DIR%";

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

/// What a package or list means by `path`, which may start with `%EXE_DIR%/`.
pub fn resolve(path: &RelPath, exe_dir: Option<&RelPath>) -> Result<Dest> {
    let exe = RelPath::try_from(EXE_DIR.to_owned())?;
    match relocate(path, &exe, &RelPath::folder()) {
        None => path.to_string().try_into(),
        Some(rest) => {
            let dir = exe_dir.with_context(|| {
                format!("{path}: no mod here says what {EXE_DIR} is; the game's package should, as exe-dir")
            })?;
            let path = relocate(&rest, &RelPath::folder(), dir).context("it's a folder")?;
            path.to_string().try_into()
        }
    }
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
                bail!(
                    "{text:?} isn't in the game folder, {EXE_DIR}/, {LOCAL_APP_DATA}/ or {ROAMING_APP_DATA}/"
                )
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
    fn exe_dir_is_whatever_the_game_says() -> Result<()> {
        let path = |text: &str| RelPath::try_from(text.to_owned());
        let dll = path("%EXE_DIR%/a.dll")?;
        let resolved = |dir: Option<&RelPath>| resolve(&dll, dir).map(|dest| dest.to_string());
        assert_eq!(resolved(Some(&path("Game/Win64")?))?, "Game/Win64/a.dll");
        assert_eq!(resolved(Some(&path(".")?))?, "a.dll");
        assert!(resolved(None).is_err());
        assert_eq!(resolve(&path("a.dll")?, None)?.to_string(), "a.dll");
        Ok(())
    }
}
