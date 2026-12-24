//! What a list says about the game itself, over what the game's package says.

use crate::app_id::AppId;
use crate::choice::GamePlace;
use crate::rel_path::RelPath;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "Written")]
pub struct GameChoice {
    pub place: Option<GamePlace>,
    /// The folder with the game's program.
    pub exe_dir: Option<RelPath>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Written {
    steam: Option<AppId>,
    path: Option<PathBuf>,
    exe_dir: Option<RelPath>,
}

impl TryFrom<Written> for GameChoice {
    type Error = anyhow::Error;
    fn try_from(written: Written) -> Result<Self> {
        let place = match (written.steam, written.path) {
            (Some(_), Some(_)) => bail!("game needs steam or path, not both"),
            (Some(app), None) => Some(GamePlace::Steam(app)),
            (None, Some(path)) => Some(GamePlace::Path(path)),
            (None, None) => None,
        };
        Ok(Self {
            place,
            exe_dir: written.exe_dir,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_place_at_most() -> Result<()> {
        let game: GameChoice = toml::from_str("steam = 1\nexe-dir = 'Bin'")?;
        assert_eq!(game.place, Some(GamePlace::Steam(AppId(1))));
        assert!(game.exe_dir.is_some());
        assert!(toml::from_str::<GameChoice>("steam = 1\npath = '/x'").is_err());
        assert!(toml::from_str::<GameChoice>("name = 'x'").is_err());
        Ok(())
    }
}
