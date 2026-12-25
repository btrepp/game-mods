//! A settings file, as it's written.

use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::settings::SettingsFile;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrittenSettingsFile {
    path: RelPath,
    /// By its name in `requires`.
    tool: String,
}

pub fn read(
    written: BTreeMap<String, WrittenSettingsFile>,
    requires: &BTreeMap<String, PackageId>,
) -> Result<BTreeMap<String, SettingsFile>> {
    let one = |(name, WrittenSettingsFile { path, tool })| {
        let tool = self::tool(&tool, requires).with_context(|| format!("settings.{name}"))?;
        Ok((name, SettingsFile { path, tool }))
    };
    written.into_iter().map(one).collect()
}

/// The package that a file calls this.
pub fn tool(name: &str, requires: &BTreeMap<String, PackageId>) -> Result<PackageId> {
    let id = requires.get(name).cloned();
    id.with_context(|| format!("the tool {name:?} isn't in requires"))
}
