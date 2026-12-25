//! `game.toml` as it's written. It only says things about a game, so that mods needn't.

use crate::app_id::AppId;
use crate::manifest::{Game, GameFacts, Manifest};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::tag::Tag;
use crate::takes::Takes;
use crate::written;
use crate::written_settings::{self, WrittenSettingsFile};
use anyhow::Result;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct WrittenGame {
    description: String,
    #[serde(default)]
    tags: Vec<Tag>,
    steam: Option<AppId>,
    exe_dir: Option<RelPath>,
    anti_cheat: Option<String>,
    /// Any name → the package. The tools for its settings files, and mods that everyone should have
    /// unless they turn them off.
    #[serde(default)]
    requires: BTreeMap<String, PackageId>,
    /// Any name → a settings file, which mods can set values in.
    #[serde(default)]
    settings: BTreeMap<String, WrittenSettingsFile>,
}

impl TryFrom<WrittenGame> for Manifest {
    type Error = anyhow::Error;
    fn try_from(written: WrittenGame) -> Result<Self> {
        let WrittenGame {
            description,
            tags,
            steam,
            exe_dir,
            anti_cheat,
            requires,
            settings,
        } = written;
        Ok(Self {
            description,
            tags,
            game: Some(Game::Is(GameFacts {
                steam,
                exe_dir,
                anti_cheat,
            })),
            settings: written_settings::read(settings, &requires)?,
            requires: written::by_package(requires, BTreeMap::new())?,
            tool: None,
            takes: Takes::default(),
            platforms: BTreeMap::new(),
            overrides: BTreeMap::new(),
            values: BTreeMap::new(),
            game_values: BTreeMap::new(),
        })
    }
}
