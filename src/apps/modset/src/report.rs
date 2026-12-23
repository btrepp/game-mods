//! What the player sees.

use crate::game::Game;
use crate::game_id::GameId;
use crate::lock::{self, Lock, Locked};
use crate::manifest::{Origin, Package};
use crate::plan::Plan;
use crate::resolve::Packages;

pub fn game(game: &Game, packages: &Packages) {
    say!("{} ({})", game.name, game.dir.display());
    for (id, Package { origin, manifest }) in packages {
        let from = match origin {
            Origin::Local(folder) => format!(" (from {})", folder.display()),
            Origin::Download { locked, .. } => locked
                .from
                .as_ref()
                .map(|from| format!(" (from {from})"))
                .unwrap_or_default(),
        };
        say!("  {id}{from}: {}", manifest.description);
    }
}

pub fn plan(plan: &Plan) {
    for path in &plan.blocked {
        say!("  in the way (not modset's, or changed since): {path}");
    }
    for path in &plan.left_behind {
        say!("  leaving {path}: changed since modset wrote it");
    }
    for edit in &plan.edit {
        for change in &edit.changes {
            say!("  {} {change}", edit.path);
        }
    }
    match (plan.write.len(), plan.remove.len()) {
        (0, 0) if plan.edit.is_empty() => say!("  no files to change"),
        (0, 0) => {}
        (write, remove) => say!("  {write} files to write, {remove} to remove"),
    }
}

pub fn unused_patches(patches: &[String]) {
    for what in patches {
        say!("  warning: nothing here uses {what}, which you patched");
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
            Some(was) => say!("  {}: {} -> {}", p.name, version(was), version(p)),
            None => say!("  {}: {}", p.name, version(p)),
        }
    }
}

/// What to call it: its release, or its checksum if it was only a link.
fn version(locked: &Locked) -> String {
    locked
        .release
        .clone()
        .unwrap_or_else(|| locked.sha256.to_string())
}

/// Modded folders that no list covers. Only mentioned: clearing them could be a surprise.
pub fn unlisted(game: &Game) {
    say!(
        "{} still has mods from modset, but no list; an empty list would remove them",
        game.name
    );
}
