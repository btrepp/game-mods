//! Which game a mod is for, as it's written: an address, or the `game.toml` next to it.

use crate::definition::{self, File};
use crate::manifest::Game;
use crate::package_id::PackageId;
use anyhow::{Result, bail};

/// How a mod says that its game is in the same package.
pub fn beside() -> String {
    format!("./{}", definition::name(File::Game))
}

impl TryFrom<String> for Game {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text == beside() {
            return Ok(Self::Beside);
        }
        if text.starts_with('.') {
            bail!(
                "game can only be {:?} or an address, not {text:?}",
                beside()
            );
        }
        Ok(Self::For(PackageId::try_from(text)?))
    }
}
