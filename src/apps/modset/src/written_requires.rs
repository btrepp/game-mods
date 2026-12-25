//! What a package requires, as it's written: an address, or that with the folder it goes in, or the version
//! to stay with.

use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::version::{self, Version};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(try_from = "toml::Value")]
pub struct Required {
    pub id: PackageId,
    pub place: Option<RelPath>,
    pub version: Option<Version>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placed {
    #[serde(rename = "mod")]
    id: PackageId,
    #[serde(rename = "in")]
    place: Option<RelPath>,
    at: Option<String>,
}

impl TryFrom<toml::Value> for Required {
    type Error = anyhow::Error;
    fn try_from(written: toml::Value) -> anyhow::Result<Self> {
        if let toml::Value::String(id) = written {
            let id = id.try_into()?;
            return Ok(Self {
                id,
                place: None,
                version: None,
            });
        }
        let Placed { id, place, at } = written.try_into()?;
        let version = at.map(|at| version::read(&id, at)).transpose()?;
        Ok(Self { id, place, version })
    }
}
