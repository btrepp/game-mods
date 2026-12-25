//! What a package has for one build of the game, as it's written.

use crate::manifest::{Edit, Launch, Source, Variant};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::written_settings;
use anyhow::Result;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrittenVariant {
    source: Option<Source>,
    #[serde(default)]
    files: BTreeMap<RelPath, RelPath>,
    #[serde(default)]
    edits: Vec<WrittenEdit>,
    #[serde(default)]
    hide: BTreeSet<RelPath>,
    #[serde(default)]
    launch: Launch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenEdit {
    file: RelPath,
    /// By its name in `requires`.
    tool: String,
    #[serde(default)]
    args: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    with: BTreeMap<String, RelPath>,
}

pub fn read(written: WrittenVariant, requires: &BTreeMap<String, PackageId>) -> Result<Variant> {
    let edit = |edit: WrittenEdit| -> Result<Edit> {
        Ok(Edit {
            file: edit.file,
            tool: written_settings::tool(&edit.tool, requires)?,
            args: edit.args,
            with: edit.with,
        })
    };
    Ok(Variant {
        source: written.source,
        files: written.files,
        edits: written.edits.into_iter().map(edit).collect::<Result<_>>()?,
        hide: written.hide,
        launch: written.launch,
    })
}
