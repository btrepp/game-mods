//! `game.toml` as it's written. It only says things about a game, so that mods needn't.

use crate::app_id::AppId;
use crate::manifest::{Game, GameFacts, Manifest};
use crate::rel_path::RelPath;
use crate::settings::SettingsFile;
use crate::tag::Tag;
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
    /// Any name → a settings file, which mods can set values in.
    #[serde(default)]
    settings: BTreeMap<String, SettingsFile>,
}

impl From<WrittenGame> for Manifest {
    fn from(written: WrittenGame) -> Self {
        let WrittenGame {
            description,
            tags,
            steam,
            exe_dir,
            settings,
        } = written;
        Self {
            description,
            tags,
            game: Some(Game::Is(GameFacts { steam, exe_dir })),
            requires: BTreeMap::new(),
            tool: None,
            platforms: BTreeMap::new(),
            overrides: BTreeMap::new(),
            settings,
            values: BTreeMap::new(),
            game_values: BTreeMap::new(),
        }
    }
}
