//! Carries out a plan.

use crate::game::{self, Game};
use crate::game_dir;
use crate::plan::Plan;
use crate::state::{self, Setting, State};
use anyhow::{Result, bail};

/// Changes nothing unless the whole plan can go ahead. Returns the state afterwards.
pub fn apply(game: &Game, plan: &Plan, before: &State) -> Result<State> {
    if !plan.blocked.is_empty() {
        bail!("nothing changed: move the files marked \"in the way\" first");
    }
    let changes = !(plan.write.is_empty() && plan.edit.is_empty() && plan.remove.is_empty());
    if changes && game::is_running(game) {
        bail!("nothing changed: quit the game first");
    }
    // Claim new files before writing them, so an interrupted run still knows they're ours. The
    // same goes for settings.
    let mut claimed = before.clone();
    for (path, entry) in &plan.owned {
        claimed
            .files
            .entry(path.clone())
            .or_insert_with(|| entry.clone());
    }
    let same =
        |a: &Setting, b: &Setting| (&a.file, &a.section, &a.key) == (&b.file, &b.section, &b.key);
    claimed
        .settings
        .retain(|old| !plan.settings.iter().any(|new| same(old, new)));
    claimed.settings.extend(plan.settings.iter().cloned());
    state::save(&game.dir, &claimed)?;
    for (path, file) in &plan.write {
        game_dir::write(
            game::root(game, path.root)?,
            &path.path,
            &file.bytes,
            file.executable,
        )?;
    }
    for edit in &plan.edit {
        game_dir::write(
            game::root(game, edit.path.root)?,
            &edit.path.path,
            &edit.bytes,
            false,
        )?;
    }
    for path in &plan.remove {
        game_dir::remove(game::root(game, path.root)?, &path.path)?;
    }
    let after = State {
        files: plan.owned.clone(),
        settings: plan.settings.clone(),
        launch: before.launch.clone(),
        list: before.list.clone(),
        build: before.build,
    };
    state::save(&game.dir, &after)?;
    Ok(after)
}
