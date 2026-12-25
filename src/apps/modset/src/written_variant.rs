//! What a package has for one build of the game, as it's written.

use crate::manifest::{Edit, Launch, Source, Variant};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use anyhow::{Context, Result};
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
    with: RelPath,
}

pub fn read(written: WrittenVariant, requires: &BTreeMap<String, PackageId>) -> Result<Variant> {
    let edit = |WrittenEdit { file, tool, with }| -> Result<Edit> {
        let id = requires.get(&tool);
        let tool = id.with_context(|| format!("the tool {tool:?} isn't in requires"))?;
        Ok(Edit {
            file,
            tool: tool.clone(),
            with,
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
