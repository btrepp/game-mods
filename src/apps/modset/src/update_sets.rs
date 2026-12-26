//! Newer mods for the sets in `auto-update-sets` that are applied. This only gets them ready, and says so in the
//! lock: they go in the next time the game starts, as nothing should change under one that's running.

use crate::bisect;
use crate::config;
use crate::game::{self, Game};
use crate::held::{self, Held};
use crate::known_game;
use crate::lock::{self, Lock};
use crate::newer;
use crate::old_locks;
use crate::report;
use crate::set_name::SetName;
use crate::state::{self, State};
use crate::steam;
use crate::undone;
use crate::{How, update};
use anyhow::{Result, bail};
use std::path::Path;

/// One that can't doesn't keep the others from it.
pub fn run(config: &Path, steam: Option<&Path>) -> Result<()> {
    let steam = steam::installed(steam)?;
    let mut held = Held::new();
    for set in config::preferences(config)?.auto_update_sets {
        if bisect::is_on(config, &set) {
            continue;
        }
        let lock = lock::load(&config::lock_file(config, &set))?;
        let Some(place) = lock.game.clone() else {
            continue;
        };
        let Ok(game) = game::locate(&set, place, &steam) else {
            continue;
        };
        if !follows(&set, &state::load(&game)?) {
            continue;
        }
        if let Err(e) = one(config, &set, &lock, &game) {
            say!("{set}: couldn't update by itself: {e:#}");
            held.insert(set.to_string(), format!("{e:#}"));
        }
    }
    held::save(&held)
}

/// Only what `modset launch` starts can change by itself.
fn follows(set: &SetName, state: &State) -> bool {
    state.set.as_ref() == Some(set) && state.overlay
}

fn one(config: &Path, set: &SetName, lock: &Lock, game: &Game) -> Result<()> {
    let undone = undone::load(config, set)?;
    let picked = newer::pick(config, set, &lock.packages, &undone)?;
    if picked.lock.packages == lock.packages {
        say!("{set}: up to date");
        return Ok(());
    }
    known_game(set, &picked.packages)?;
    if picked.lock.game != lock.game {
        bail!("it's for another game now");
    }
    // Downloads everything too, so that the game doesn't have to wait for that.
    let (overrides, packages) = (&picked.overrides, &picked.packages);
    update(config, set, How::Check, game, overrides, packages)?;
    let file = config::lock_file(config, set);
    if lock::load(&file)? != *lock {
        bail!("it was changed in the meantime"); // by the player, so that's what counts
    }
    old_locks::keep(config, set, lock)?;
    lock::save(&file, &picked.lock)?;
    report::updated(set, &lock.packages, &picked.lock.packages);
    Ok(())
}
