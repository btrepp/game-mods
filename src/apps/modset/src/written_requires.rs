//! What a package requires, as it's written: an address, or that with the folder it goes in.

use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(try_from = "toml::Value")]
pub struct Required {
    pub id: PackageId,
    pub place: Option<RelPath>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placed {
    #[serde(rename = "mod")]
    id: PackageId,
    #[serde(rename = "in")]
    place: Option<RelPath>,
}

impl TryFrom<toml::Value> for Required {
    type Error = anyhow::Error;
    fn try_from(written: toml::Value) -> anyhow::Result<Self> {
        if let toml::Value::String(id) = written {
            let id = id.try_into()?;
            return Ok(Self { id, place: None });
        }
        let Placed { id, place } = written.try_into()?;
        Ok(Self { id, place })
    }
}
