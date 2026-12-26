//! What the player sees.

use crate::choice::Choices;
use crate::game::{self, Game};
use crate::lock::{self, Locked};
use crate::manifest::{Origin, Package};
use crate::newer;
use crate::over::Replaced;
use crate::package_id::{self, PackageId};
use crate::plan::Plan;
use crate::resolve::{self, Packages};
use crate::set_name::SetName;
use crate::versions::Clash;
use std::path::Path;

/// A set's game goes over what its mods say, which can be a mistake.
pub fn for_others(packages: &Packages) {
    for (id, named) in resolve::for_others(packages) {
        say!("  careful: {id} is for {named}. Only use it if that's the same game");
    }
}

pub fn game(game: &Game, packages: &Packages, overrides: &Choices) {
    say!("{} ({})", game.name, game.dir.display());
    for (
        id,
        Package {
            origin, manifest, ..
        },
    ) in packages
    {
        let from = match origin {
            Origin::Local(folder) => format!(" (from {})", folder.display()),
            Origin::Git { locked, .. } => locked
                .from
                .as_ref()
                .map(|from| format!(" (from {from})"))
                .unwrap_or_default(),
        };
        let external = overrides.get(id).is_some_and(|choice| choice.external);
        let external = if external { " (installed by you)" } else { "" };
        let tags: Vec<String> = manifest
            .tags
            .iter()
            .map(|tag| format!(" [{tag}]"))
            .collect();
        let tags = tags.concat();
        say!("  {id}{from}{external}: {}{tags}", manifest.description);
    }
    for_others(packages);
    let used = |id: &PackageId| {
        packages
            .keys()
            .any(|package| package_id::address(package) == id)
    };
    for (id, choice) in overrides.iter().filter(|(id, _)| !used(id)) {
        if choice.off {
            say!("  {id}: off, as your set says");
        } else {
            say!("  (override for {id} not used: nothing here has it)");
        }
    }
    for (id, choice) in overrides.iter().filter(|(id, _)| used(id)) {
        for other in choice.over.iter().filter(|other| !used(other)) {
            say!("  (override for {id} is over {other}, but nothing here has that)");
        }
    }
}

/// Not about the same files in another commit, which don't matter to anybody.
pub fn clashes(clashes: &[Clash]) {
    for Clash { id, said, used } in clashes {
        let others = said.iter().filter(|(_, its)| !newer::is_same(its, used));
        let others: Vec<String> = others
            .map(|(by, its)| format!("{by} was made with {}", version(its)))
            .collect();
        if !others.is_empty() {
            say!(
                "  careful: {}, but this uses {id} {}, the newer one. To choose, give it an at in your set's [override]",
                others.join(", "),
                version(used)
            );
        }
    }
}

/// Like `891caeb of 2026-12-25`.
fn version(locked: &Locked) -> String {
    let commit: String = locked.commit.to_string().chars().take(7).collect();
    match &locked.date {
        Some(date) => {
            let day: String = date.to_string().chars().take(10).collect();
            format!("{commit} of {day}")
        }
        None => commit,
    }
}

pub fn replaced(replaced: &Replaced) {
    for ((by, other), files) in replaced {
        say!("  using {by}'s instead of {other}'s:");
        for path in files {
            say!("    {path}");
        }
    }
}

pub fn plan(game: &Game, plan: &Plan) {
    for path in &plan.blocked {
        let place = game::place(game, path);
        if plan.touched.contains(path) {
            say!("  in the way (changed since modset wrote it): {place}");
        } else {
            say!("  in the way (not modset's): {place}");
        }
    }
    if !plan.touched.is_empty() {
        say!("  to go back to what modset wrote, delete the changed one");
    }
    if plan.blocked.len() > plan.touched.len() {
        say!(
            "  if you installed that mod yourself, give it external = true in your set's [override]"
        );
    }
    for path in &plan.left_behind {
        // The game's own have their own message.
        if !plan.restore.contains(path) {
            say!("  leaving {path}: changed since modset wrote it");
        }
    }
    for path in &plan.hiding.hide {
        say!("  moving the game's {path} out of the way");
    }
    for path in &plan.hiding.put_back {
        say!("  putting the game's {path} back");
    }
    for path in &plan.stale {
        if plan.edit.iter().any(|edit| edit.path == *path) {
            say!("  the game's own {path} is a new one, so changing that instead:");
        } else {
            say!("  putting the game's own {path} back");
        }
    }
    for (path, _) in plan.write.iter().filter(|(_, file)| file.over.is_some()) {
        say!("  changing the game's own {path}");
    }
    for path in &plan.restore {
        if plan.left_behind.contains(path) {
            say!("  leaving the game's own {path}: it's a new one");
        } else {
            say!("  putting the game's own {path} back");
        }
    }
    for edit in &plan.edit {
        say!("  changing {}:", edit.path);
        for change in &edit.changes {
            say!("  {change}");
        }
    }
    match (plan.write.len(), plan.remove.len()) {
        (0, 0)
            if plan.edit.is_empty()
                && plan.stale.is_empty()
                && plan.restore.is_empty()
                && plan.hiding.hide.is_empty()
                && plan.hiding.put_back.is_empty() =>
        {
            say!("  no files to change")
        }
        (0, 0) => {}
        (write, remove) => say!("  {write} files to write, {remove} to remove"),
    }
}

/// Before the plan for that.
pub fn moving(to_overlay: bool) {
    if to_overlay {
        say!("  taking the mods out of the game's folder, to layer them over it instead:");
    } else {
        say!("  taking the mods out of modset's folder, to copy them into the game's instead:");
    }
}

pub fn leftovers(folder: Option<&Path>) {
    if let Some(folder) = folder {
        say!(
            "  what the game or its mods saved while layered is still in {}",
            folder.display()
        );
    }
}

pub fn updated(set: &SetName, old: &[Locked], new: &[Locked]) {
    if old == new {
        say!("{set}: up to date");
        return;
    }
    say!("{set}: changed; run `modset apply {set}` to install");
    versions(old, new);
}

pub fn versions(old: &[Locked], new: &[Locked]) {
    for line in changes(old, new) {
        say!("{line}");
    }
}

pub fn changes(old: &[Locked], new: &[Locked]) -> Vec<String> {
    let one = |p: &Locked| match lock::get(old, &p.name) {
        Some(was) => format!("  {}: {} -> {}", p.name, version(was), version(p)),
        None => format!("  {}: {}", p.name, version(p)),
    };
    let new = new.iter().filter(|p| !old.contains(p));
    new.map(one).collect()
}
