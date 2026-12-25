//! What modset did to a game, kept in the player's own folder for such things.

use crate::chain::Note;
use crate::copies::Copies;
use crate::dest::Dest;
use crate::digest::{self, Digest};
use crate::dirs;
use crate::game::Game;
use crate::game_files::Changed;
use crate::hide::Hidden;
use crate::lock::Locked;
use crate::set_name::SetName;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Owned {
    /// Its contents when modset wrote it.
    pub sha256: Digest,
    /// Others it may have, as modset was changing it when it was interrupted.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub or: BTreeSet<Digest>,
}

pub fn owned(sha256: Digest) -> Owned {
    Owned {
        sha256,
        or: BTreeSet::new(),
    }
}

/// Whether nobody else changed it since.
pub fn is_untouched(owned: &Owned, now: &Digest) -> bool {
    owned.sha256 == *now || owned.or.contains(now)
}

pub type OwnedFiles = BTreeMap<Dest, Owned>;

/// What tools did to files that are the player's or the game's, in that order, to undo later.
pub type Notes = BTreeMap<Dest, Vec<Note>>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct State {
    pub files: OwnedFiles,
    #[serde(default, skip_serializing_if = "Notes::is_empty")]
    pub notes: Notes,
    /// The game's own files that are out of the way.
    #[serde(default, skip_serializing_if = "Hidden::is_empty")]
    pub hidden: Hidden,
    /// Copies over the game's own files, with modset's settings in them.
    #[serde(default, skip_serializing_if = "Copies::is_empty")]
    pub copies: Copies,
    /// Which of `files` are changed copies of the game's own.
    #[serde(default, skip_serializing_if = "Changed::is_empty")]
    pub changed: Changed,
    /// Whether the files are in a folder over the game's, rather than in it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overlay: bool,
    /// What `modset launch` should run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The Steam launch option modset set, or told the player to.
    pub launch: Option<String>,
    /// The set that was applied.
    #[serde(default)]
    pub set: Option<SetName>,
    /// Of the lock that was applied, to see whether there's another now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<Digest>,
    /// The game's Steam build when its mods were last applied.
    pub build: Option<u32>,
}

pub fn lock_digest(packages: &[Locked]) -> Result<Digest> {
    Ok(digest::of(&serde_json::to_vec(packages)?))
}

/// Whether any of it is in the game.
pub fn is_installed(state: &State) -> bool {
    !(state.files.is_empty()
        && state.notes.is_empty()
        && state.hidden.is_empty()
        && state.copies.is_empty())
}

pub fn load(game: &Game) -> Result<State> {
    let file = file(game)?;
    let shown = file.display();
    match std::fs::read(&file) {
        Ok(bytes) => read(&bytes).with_context(|| format!("{shown} is damaged")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(State::default()),
        Err(e) => Err(e).with_context(|| format!("reading {shown}")),
    }
}

fn read(bytes: &[u8]) -> Result<State> {
    /// Settings, as modset kept track of them before it had tools for them.
    #[derive(Deserialize)]
    struct Old {
        #[serde(default)]
        settings: Vec<serde_json::Value>,
    }
    for old in serde_json::from_slice::<Old>(bytes)?.settings {
        say!("  warning: an older modset made this setting, and this one won't put it back: {old}");
    }
    Ok(serde_json::from_slice(bytes)?)
}

pub fn save(game: &Game, state: &State) -> Result<()> {
    let file = file(game)?;
    if *state == State::default() {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            Ok(()) | Err(_) => Ok(()),
        };
    }
    std::fs::create_dir_all(dirs::state()?)?;
    crate::game_dir::replace(&file, serde_json::to_vec_pretty(state)?)
}

/// Steam can move a game to another library, so that goes by its ID in that Steam. For other games,
/// the folder is all there is to go by.
pub fn name(game: &Game) -> Result<String> {
    Ok(match &game.steam {
        Some(steam) => format!("{}-{}", steam.app.0, short(&dirs::full(&steam.root)?)),
        None => short(&game.dir),
    })
}

fn file(game: &Game) -> Result<PathBuf> {
    Ok(dirs::state()?.join(format!("{}.json", name(game)?)))
}

fn short(path: &Path) -> String {
    let digest = digest::of(path.as_os_str().as_encoded_bytes()).to_string();
    digest.chars().take(10).collect()
}
