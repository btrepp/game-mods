//! Which set to start a game with, when it has several: asked each time, in place of applying another.

use crate::app_id::AppId;
use crate::choice::GamePlace;
use crate::config;
use crate::dirs;
use crate::game::Game;
use crate::layers;
use crate::lock;
use crate::popup::{self, Popup};
use crate::set_name::SetName;
use crate::state::State;
use anyhow::{Context, Result};
use std::path::Path;

pub enum Choice {
    /// What's applied now.
    Same,
    /// The set to have instead, or none. The window stays for as long as that takes.
    Other(Option<SetName>, Box<Popup>),
    DontStart,
}

pub fn ask(game: &Game, state: &State) -> Result<Choice> {
    let dir = dirs::config()?;
    let Some(steam) = &game.steam else {
        return Ok(Choice::Same);
    };
    // A copied set can have a launch option of its own, so another can't take its place here.
    if !layers::suit(config::preferences(&dir)?.files, game) {
        return Ok(Choice::Same);
    }
    let sets = sets_for(&dir, steam.app)?;
    if sets.len() < 2 {
        return Ok(Choice::Same);
    }
    let mut popup = match popup::open(&game.name, steam.app) {
        Ok(popup) => popup,
        Err(e) => {
            say!("couldn't ask which set to start: {e:#}");
            return Ok(Choice::Same);
        }
    };
    let none = sets.len();
    let now = state.set.as_ref();
    let at = sets.iter().position(|set| Some(set) == now).unwrap_or(none);
    let mut items: Vec<String> = sets.iter().map(ToString::to_string).collect();
    items.push("No mods".to_owned());
    let chosen = popup::choose(&mut popup, &game.name, items, at).context("asking which set")?;
    let Some(chosen) = chosen else {
        return Ok(Choice::DontStart);
    };
    if chosen == at {
        return Ok(Choice::Same);
    }
    popup::wait(&popup, "Changing the mods…")?;
    Ok(Choice::Other(sets.into_iter().nth(chosen), Box::new(popup)))
}

fn sets_for(dir: &Path, app: AppId) -> Result<Vec<SetName>> {
    let mut all = Vec::new();
    for set in config::sets(dir)? {
        let place = lock::load(&config::lock_file(dir, &set))?.game;
        if matches!(place, Some(GamePlace::Steam(its)) if its == app) {
            all.push(set);
        }
    }
    Ok(all)
}
