//! What modset did to a game, kept in the game folder.

use crate::dest::Dest;
use crate::digest::Digest;
use crate::set_name::SetName;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

pub const FILE: &str = ".modset.json";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Owned {
    /// Its contents when modset wrote it.
    pub sha256: Digest,
}

pub type OwnedFiles = BTreeMap<Dest, Owned>;

/// A setting that modset changed, to put back once nothing asks for it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Setting {
    pub file: Dest,
    /// `""` for none.
    pub section: String,
    pub key: String,
    pub value: String,
    /// Its value before: `None` if it wasn't there.
    pub was: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct State {
    pub files: OwnedFiles,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<Setting>,
    /// The Steam launch option modset set, or told the player to.
    pub launch: Option<String>,
    /// The set that was applied.
    #[serde(default)]
    pub set: Option<SetName>,
    /// The game's Steam build when its mods were last applied.
    pub build: Option<u32>,
}

pub fn load(game: &Path) -> Result<State> {
    match std::fs::read(game.join(FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| format!("{FILE} is damaged")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(State::default()),
        Err(e) => Err(e).with_context(|| format!("reading {FILE}")),
    }
}

pub fn save(game: &Path, state: &State) -> Result<()> {
    let path = game.join(FILE);
    if *state == State::default() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            Ok(()) | Err(_) => Ok(()),
        };
    }
    crate::game_dir::replace(&path, &serde_json::to_vec_pretty(state)?, false)
}
