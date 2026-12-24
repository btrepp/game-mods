//! Where a file goes: in the game folder, or in the player's local app data, where many
//! Windows games keep settings.

use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Windows' own name for it. Under Proton it's in the game's prefix.
const LOCAL_APP_DATA: &str = "%LOCALAPPDATA%";

/// The folder with the game's program, which the game's package gives.
const EXE_DIR: &str = "%EXE_DIR%";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
    Game,
    LocalAppData,
}

/// Written `BepInEx/x.cfg`, or `%LOCALAPPDATA%/Game/x.ini`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Dest {
    pub root: Root,
    pub path: RelPath,
}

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
            None | Some(_) if text.starts_with('%') => {
                bail!("{text:?} isn't in the game folder, {EXE_DIR}/ or {LOCAL_APP_DATA}/")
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_as_written() -> Result<()> {
        for text in ["a/b.cfg", "%LOCALAPPDATA%/Game/x.ini"] {
            assert_eq!(Dest::try_from(text.to_owned())?.to_string(), text);
        }
        for bad in [
            "%APPDATA%/x",
            "%LOCALAPPDATA%",
            "%LOCALAPPDATA%/../x",
            "../x",
        ] {
            assert!(Dest::try_from(bad.to_owned()).is_err(), "{bad}");
        }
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
