//! What a package can require: another package, or an installed game.

use crate::app_id::AppId;
use crate::package_id::PackageId;
use serde::Deserialize;

/// `steam/4452700` is a game Steam has installed; any other `owner/name` is a package.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Dependency {
    Steam(AppId),
    Package(PackageId),
}

impl TryFrom<String> for Dependency {
    type Error = anyhow::Error;
    fn try_from(text: String) -> anyhow::Result<Self> {
        match text.strip_prefix("steam/") {
            Some(id) => Ok(Self::Steam(id.to_owned().try_into()?)),
            None => Ok(Self::Package(text.try_into()?)),
        }
    }
}
