//! Moving what's installed from the game's folder to modset's, or back. All of it is worked out before
//! anything changes, so this can say what will be where once the old install is out.

use crate::content::Content;
use crate::dest::{Dest, Root};
use crate::game::{self, Game};
use crate::game_dir;
use crate::hide;
use crate::plan::Plan;
use anyhow::Result;

/// Taking everything out of where it is now.
pub struct Leaving<'a> {
    pub from: &'a Game,
    pub plan: Plan,
}

/// What a file will be in the new place.
pub fn read(leaving: &Leaving, to: &Game, file: &Dest) -> Result<Option<Content>> {
    let tree = game::root(to, file.root)?;
    let is_new_place = match file.root {
        // The game's folder has nothing of modset's, or modset's has its own say in this.
        Root::Game => tree.below.is_none() || game_dir::has_own(&tree, &file.path)?,
        Root::LocalAppData | Root::AppData => false,
    };
    if is_new_place {
        return game_dir::read(&tree, &file.path);
    }
    let Leaving { from, plan } = leaving;
    if plan.remove.contains(file) {
        return Ok(None);
    }
    match plan.edit.iter().find(|edit| edit.path == *file) {
        Some(edit) => Ok(Some(Content::Here(edit.bytes.clone()))),
        None => hide::read(from, &plan.hiding, file),
    }
}

/// Whether the game's own file or folder will be there.
pub fn is_there(leaving: &Leaving, to: &Game, path: &Dest) -> Result<bool> {
    let tree = game::root(to, path.root)?;
    let comes_back = tree.below.is_some() && leaving.plan.hiding.put_back.contains(path);
    Ok(comes_back || game_dir::is_there(&tree, &path.path)?)
}
