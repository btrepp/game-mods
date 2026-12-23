//! What the player sees.

use crate::game::Game;
use crate::game_id::GameId;
use crate::lock::{self, Lock};
use crate::manifest::{Origin, Package};
use crate::plan::Plan;
use crate::resolve::Packages;
use std::collections::BTreeSet;

pub fn game(game: &Game, packages: &Packages) {
    say!("{} ({})", game.name, game.dir.display());
    for (id, Package { origin, manifest }) in packages {
        let about = &manifest.package;
        match origin {
            Origin::Local(folder) => say!("  {id} {}: local, {}", about.version, folder.display()),
            Origin::Index(_) => say!("  {id} {}: {}", about.version, about.description),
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
        .filter_map(|p| p.manifest.install.launch.as_deref())
        .collect();
    if launch.is_empty() {
        say!("  done. If you set a Steam launch option for these mods, clear it");
    }
    for option in launch {
        say!("  done. Steam launch option: {option}");
    }
}

pub fn updated(game: &GameId, old: &Lock, new: &Lock) {
    if old == new {
        say!("{game}: up to date");
        return;
    }
    say!("{game}: changed; run `modset apply` to install");
    for p in new.packages.iter().filter(|p| !old.packages.contains(p)) {
        match lock::get(old, &p.name) {
            Some(was) => say!("  {} {} -> {}", p.name, was.version, p.version),
            None => say!("  {} {}", p.name, p.version),
        }
    }
}

/// Modded folders that no list covers. Only mentioned: clearing them could be a surprise.
pub fn unlisted(game: &Game) {
    say!(
        "{} still has mods from modset, but no list; an empty list would remove them",
        game.name
    );
}
