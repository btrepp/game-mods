//! What a package can require, and what can be overridden: a package or a game.

use crate::game_id::GameId;
use crate::package_id::PackageId;
use serde::Deserialize;

/// `game/stage-tour` is a game; any other `owner/name` is a package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub enum Dependency {
    Game(GameId),
    Package(PackageId),
}

impl TryFrom<String> for Dependency {
    type Error = anyhow::Error;
    fn try_from(text: String) -> anyhow::Result<Self> {
        if text.starts_with("game/") {
            Ok(Self::Game(text.try_into()?))
        } else {
            Ok(Self::Package(text.try_into()?))
        }
    }
}
