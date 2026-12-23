//! What modset did to a game, kept in the game folder.

use crate::digest::Digest;
use crate::rel_path::RelPath;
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

pub type OwnedFiles = BTreeMap<RelPath, Owned>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct State {
    pub files: OwnedFiles,
    /// The Steam launch option modset set.
    pub launch: Option<String>,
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
