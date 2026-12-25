//! Copies of the game's own files with a setting changed in them, which hide the real ones when mods
//! are layered. When Steam updates the real one, the copy has to be made again from that.

use crate::content;
use crate::dest::{Dest, Root};
use crate::digest::{self, Digest};
use crate::game::{self, Game};
use crate::game_dir;
use crate::plan::Edit;
use crate::settings::Settings;
use crate::state::{Owned, is_untouched, owned};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Copied {
    /// What the game's file was then.
    pub from: Digest,
    pub to: Owned,
}

pub type Copies = BTreeMap<Dest, Copied>;

/// Those to make again or drop, as the real file is another one now, or nothing asks for a copy.
/// Not the ones that the game has written to.
pub fn stale(game: &Game, copies: &Copies, settings: &Settings) -> Result<BTreeSet<Dest>> {
    let mut stale = BTreeSet::new();
    for (path, copy) in copies {
        let tree = game::root(game, path.root)?;
        let is_ours = game_dir::read_own(&tree, &path.path)?
            .map(|now| content::digest(&now))
            .transpose()?
            .is_some_and(|now| is_untouched(&copy.to, &now));
        let real = game_dir::read_below(&tree, &path.path)?;
        let real = real.map(|real| content::digest(&real)).transpose()?;
        if is_ours && (real.as_ref() != Some(&copy.from) || !settings.contains_key(path)) {
            stale.insert(path.clone());
        }
    }
    Ok(stale)
}

/// The copies there are once `edits` are done.
pub fn after(
    game: &Game,
    before: &Copies,
    stale: &BTreeSet<Dest>,
    edits: &[Edit],
) -> Result<Copies> {
    let mut copies = before.clone();
    copies.retain(|path, _| !stale.contains(path));
    for Edit { path, bytes, .. } in edits.iter().filter(|edit| edit.path.root == Root::Game) {
        let tree = game::root(game, path.root)?;
        let Some(real) = game_dir::read_below(&tree, &path.path)? else {
            continue;
        };
        let own = game_dir::read_own(&tree, &path.path)?;
        let own = own.map(|own| content::digest(&own)).transpose()?;
        let is_ours = own.is_none_or(|own| {
            let made = before.get(path);
            made.is_some_and(|copy| is_untouched(&copy.to, &own))
        });
        let (from, to) = (content::digest(&real)?, digest::of(bytes));
        if is_ours && from != to {
            let to = owned(to);
            copies.insert(path.clone(), Copied { from, to });
        } else {
            copies.remove(path);
        }
    }
    Ok(copies)
}
