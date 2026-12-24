//! Carries out a plan.

use crate::game::{self, Game};
use crate::game_dir;
use crate::plan::Plan;
use crate::set_name::SetName;
use crate::state::{self, Setting, State};
use anyhow::{Result, bail};

/// Changes nothing unless the whole plan can go ahead. Returns the state afterwards.
pub fn apply(game: &Game, plan: &Plan, before: &State, set: Option<SetName>) -> Result<State> {
    check(game, plan)?;
    let hiding = &plan.hiding;
    let mut claimed = claimed(plan, before, set.clone());
    claimed.overlay = game.layer.is_some();
    state::save(game, &claimed)?;
    for path in &plan.stale {
        game_dir::remove(&game::root(game, path.root)?, &path.path)?;
    }
    for path in &hiding.put_back {
        game_dir::put_back(&game::root(game, path.root)?, &path.path)?;
    }
    for (path, file) in &plan.write {
        game_dir::write(
            &game::root(game, path.root)?,
            &path.path,
            &file.bytes,
            file.executable,
        )?;
    }
    for edit in &plan.edit {
        game_dir::write(
            &game::root(game, edit.path.root)?,
            &edit.path.path,
            &edit.bytes,
            false,
        )?;
    }
    for path in &plan.remove {
        game_dir::remove(&game::root(game, path.root)?, &path.path)?;
    }
    // Last, as modset's own files can be in there from before.
    for path in &hiding.hidden {
        game_dir::set_aside(&game::root(game, path.root)?, &path.path)?;
    }
    let after = State {
        files: plan.owned.clone(),
        settings: plan.settings.clone(),
        hidden: hiding.hidden.clone(),
        copies: plan.copies.clone(),
        overlay: game.layer.is_some(),
        command: before.command.clone(),
        launch: before.launch.clone(),
        set,
        build: before.build,
    };
    state::save(game, &after)?;
    Ok(after)
}

/// Stops if any of the plan can't go ahead.
pub fn check(game: &Game, plan: &Plan) -> Result<()> {
    if !plan.blocked.is_empty() {
        bail!("nothing changed: move the files marked \"in the way\" first");
    }
    let hiding = &plan.hiding;
    let changes = !(plan.write.is_empty()
        && plan.edit.is_empty()
        && plan.remove.is_empty()
        && plan.stale.is_empty()
        && hiding.hide.is_empty()
        && hiding.put_back.is_empty());
    if changes && game::is_running(game) {
        bail!("nothing changed: quit the game first");
    }
    Ok(())
}

/// What to save before changing anything, so that an interrupted run still knows what's modset's: both
/// what was there and what's coming, as either can be there by then.
fn claimed(plan: &Plan, before: &State, set: Option<SetName>) -> State {
    let mut claimed = before.clone();
    for (path, new) in &plan.owned {
        claimed
            .files
            .entry(path.clone())
            .and_modify(|old| {
                old.or.insert(new.sha256.clone());
            })
            .or_insert_with(|| new.clone());
    }
    let same =
        |a: &Setting, b: &Setting| (&a.file, &a.path, &a.value) == (&b.file, &b.path, &b.value);
    claimed
        .settings
        .retain(|old| !plan.settings.iter().any(|new| same(old, new)));
    claimed.settings.extend(plan.settings.iter().cloned());
    for (path, new) in &plan.copies {
        claimed
            .copies
            .entry(path.clone())
            .and_modify(|old| {
                old.to.or.insert(new.to.sha256.clone());
            })
            .or_insert_with(|| new.clone());
    }
    claimed.hidden.extend(plan.hiding.hidden.iter().cloned());
    claimed.set = set.or(claimed.set);
    claimed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::WantedFiles;
    use crate::dest::Dest;
    use crate::digest;
    use crate::plan;
    use crate::settings::Fixed;

    #[test]
    fn an_interrupted_update_can_still_be_undone() -> Result<()> {
        let path = Dest::try_from("a.dll".to_owned())?;
        let has = |text: &str| {
            let file = state::owned(digest::of(text.as_bytes()));
            [(path.clone(), file)].into_iter().collect()
        };
        let before = State {
            files: has("1"),
            ..State::default()
        };
        // Interrupted twice, so any of the three can be there.
        let to = |text: &str| Plan {
            owned: has(text),
            ..Plan::default()
        };
        let state = claimed(&to("3"), &claimed(&to("2"), &before, None), None);
        let undo = |disk: &str| {
            plan::make(WantedFiles::new(), &Fixed::new(), &state, |_| {
                Ok(Some(disk.as_bytes().to_vec()))
            })
        };
        for ours in ["1", "2", "3"] {
            assert_eq!(undo(ours)?.remove.len(), 1, "{ours}");
        }
        assert_eq!(undo("theirs")?.left_behind.len(), 1);
        Ok(())
    }
}
