//! What the player sees.

use crate::game::Game;
use crate::plan::Plan;
use crate::recipe::Package;
use crate::resolve::Packages;
use std::collections::BTreeSet;

pub fn game(game: &Game, packages: &Packages) {
    say!("{} ({})", game.name, game.dir.display());
    for Package { id, local, recipe } in packages.values() {
        match local {
            Some(folder) => say!("  {id} {}: local, {}", recipe.version, folder.display()),
            None => say!("  {id} {}: {}", recipe.version, recipe.description),
        }
    }
}

pub fn plan(plan: &Plan) {
    for path in &plan.blocked {
        say!("  in the way (not modset's, or changed since): {path}");
    }
    for path in &plan.left_behind {
        say!("  leaving {path}: changed since modset wrote it");
    }
    match (plan.write.len(), plan.remove.len()) {
        (0, 0) => say!("  nothing to change"),
        (write, remove) => say!("  {write} files to write, {remove} to remove"),
    }
}

pub fn done(packages: &Packages) {
    let launch: BTreeSet<&str> = packages
        .values()
        .filter_map(|p| p.recipe.launch.as_deref())
        .collect();
    if launch.is_empty() {
        say!("  done. If you set a Steam launch option for these mods, clear it");
    }
    for option in launch {
        say!("  done. Steam launch option: {option}");
    }
}
