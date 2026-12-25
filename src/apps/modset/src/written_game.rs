//! `game.toml` as it's written. It only says things about a game, so that mods needn't.

use crate::app_id::AppId;
use crate::manifest::{Game, GameFacts, Manifest};
use crate::tag::Tag;
use crate::written::{self, Requires};
use crate::written_requires::Required;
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
    anti_cheat: Option<String>,
    /// Any name → the package. The tools for its settings files, and mods that everyone should have
    /// unless they turn them off.
    #[serde(default)]
    requires: BTreeMap<String, Required>,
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
            anti_cheat,
            requires,
            settings,
        } = written;
        let Requires {
            ids: requires,
            places,
            versions,
        } = written::requires(requires);
        Ok(Self {
            description,
            tags,
            game: Some(Game::Is(GameFacts { steam, anti_cheat })),
            settings: written_settings::read(settings, &requires)?,
            requires: written::by_package(requires, BTreeMap::new())?,
            places,
            versions,
            place: None,
            tool: None,
            platforms: BTreeMap::new(),
            overrides: BTreeMap::new(),
            values: BTreeMap::new(),
            game_values: BTreeMap::new(),
        })
    }
}
