//! Carries out a plan.

use crate::game;
use crate::game_dir;
use crate::plan::Plan;
use crate::state::{self, State};
use anyhow::{Result, bail};
use std::path::Path;

/// Changes nothing unless the whole plan can go ahead. Returns the state afterwards.
pub fn apply(dir: &Path, plan: &Plan, before: &State) -> Result<State> {
    if !plan.blocked.is_empty() {
        bail!("nothing changed: move the files marked \"in the way\" first");
    }
    let changes = !(plan.write.is_empty() && plan.edit.is_empty() && plan.remove.is_empty());
    if changes && game::is_running(dir) {
        bail!("nothing changed: quit the game first");
    }
    // Claim new files before writing them, so an interrupted run still knows they're ours.
    let mut claimed = before.clone();
    for (path, entry) in &plan.owned {
        claimed
            .files
            .entry(path.clone())
            .or_insert_with(|| entry.clone());
    }
    state::save(dir, &claimed)?;
    for (path, file) in &plan.write {
        game_dir::write(dir, path, &file.bytes, file.executable)?;
    }
    for edit in &plan.edit {
        game_dir::write(dir, &edit.path, &edit.bytes, false)?;
    }
    for path in &plan.remove {
        game_dir::remove(dir, path)?;
    }
    let after = State {
        files: plan.owned.clone(),
        launch: before.launch.clone(),
    };
    state::save(dir, &after)?;
    Ok(after)
}
