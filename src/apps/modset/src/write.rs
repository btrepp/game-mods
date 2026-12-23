//! Carries out a plan.

use crate::game;
use crate::game_dir;
use crate::plan::Plan;
use crate::state::{self, OwnedFiles};
use anyhow::{Context, Result, bail};
use std::path::Path;

/// Changes nothing unless the whole plan can go ahead.
pub fn apply(dir: &Path, plan: &Plan, before: &OwnedFiles) -> Result<()> {
    if !plan.blocked.is_empty() {
        bail!("nothing changed: move the files marked \"in the way\" first");
    }
    let real = dir.canonicalize().context("game folder")?;
    if (!plan.write.is_empty() || !plan.remove.is_empty()) && game::is_running(&real) {
        bail!("nothing changed: quit the game first");
    }
    // Claim new files before writing them, so an interrupted run still knows they're ours.
    let mut claimed = before.clone();
    for (path, entry) in &plan.owned {
        claimed.entry(path.clone()).or_insert_with(|| entry.clone());
    }
    state::save(dir, &claimed)?;
    for (path, file) in &plan.write {
        game_dir::write(dir, path, &file.bytes, file.executable)?;
    }
    for path in &plan.remove {
        game_dir::remove(dir, path)?;
    }
    state::save(dir, &plan.owned)
}
