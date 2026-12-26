//! The player's sets and modset itself, without touching any game.

use crate::app_id::AppId;
use crate::args::{Manage, Task};
use crate::auto_update;
use crate::choice::GamePlace;
use crate::config;
use crate::edit;
use crate::edit_set;
use crate::fetch;
use crate::game::{self, Game};
use crate::held;
use crate::home;
use crate::known_game;
use crate::lock::{self, Locked};
use crate::lock_folder;
use crate::manifest::{Manifest, Origin, game_facts};
use crate::package_id::PackageId;
use crate::pick::{self, Picked};
use crate::report;
use crate::self_update;
use crate::set_name::SetName;
use crate::state;
use crate::steam;
use crate::version::Want;
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

pub fn run(asked: &Manage) -> Result<()> {
    let Manage { task, config, .. } = asked;
    match task {
        Task::List(game) => {
            let steam = steam::installed(asked.steam.as_deref()).unwrap_or_default();
            list(config, game.as_deref(), &steam)
        }
        Task::AutoUpdate => auto_update::run(config, asked.steam.as_deref()),
        Task::Lock(folder, only) => lock_folder::run(config, folder, only.as_ref()),
        Task::SelfUpdate => self_update::run(&config::preferences(config)?.channel).map(|_| ()),
        Task::Add(set, package) => add(config, set, package),
        Task::Remove(set, package) => {
            config::set(config, set)?; // before making one
            edit::file::<Manifest>(&config::set_file(config, set), |text| {
                edit_set::remove(text, package)
            })?;
            say!("{set} doesn't have {package} now; run `modset apply {set}` to uninstall it");
            Ok(())
        }
    }
}

/// Looks it up too, so that a wrong address is noticed here. A game becomes the set's own.
fn add(config: &Path, set: &SetName, package: &PackageId) -> Result<()> {
    let file = config::set_file(config, set);
    let before = std::fs::read(&file).ok();
    let lock_file = config::lock_file(config, set);
    match put(config, set, package, lock::load(&lock_file)?.packages) {
        Ok(picked) => {
            lock::save(&lock_file, &picked.lock)?;
            report::for_others(&picked.packages);
        }
        Err(e) => {
            match before {
                Some(before) => std::fs::write(&file, before)?,
                None if file.exists() => std::fs::remove_file(&file)?,
                None => {}
            }
            return Err(e.context(format!("{package} wasn't added")));
        }
    }
    say!("{set} has {package}; run `modset apply {set}` to install what's in it");
    Ok(())
}

fn put(config: &Path, set: &SetName, package: &PackageId, mut keep: Vec<Locked>) -> Result<Picked> {
    let file = config::set_file(config, set);
    let found = fetch::package(package, &Want::Newest, None, &keep, config)?.package;
    if let Origin::Git { locked, .. } = &found.origin {
        keep.push((**locked).clone()); // so that it isn't looked up again
    }
    edit::file::<Manifest>(&file, |text| {
        edit_set::start(text, set);
        match game_facts(&found.manifest) {
            Some(_) => edit_set::set_game(text, package),
            None => edit_set::add(text, package),
        }
    })?;
    let picked = pick::set(config, set, &keep)?;
    home::find(&picked.packages)?;
    known_game(set, &picked.packages)?;
    Ok(picked)
}

/// By game, which their mods say. `only` is part of a game's name.
fn list(config: &Path, only: Option<&str>, steam: &BTreeMap<AppId, Game>) -> Result<()> {
    let mut games: BTreeMap<String, Vec<(SetName, bool)>> = BTreeMap::new();
    for set in config::sets(config)? {
        let place = lock::load(&config::lock_file(config, &set))?.game;
        let applied = place
            .as_ref()
            .is_some_and(|place| is_applied(&set, place, steam));
        games
            .entry(name(place, steam))
            .or_default()
            .push((set, applied));
    }
    let held = held::load();
    let by_itself = config::preferences(config)?.auto_update_sets;
    for gone in by_itself
        .iter()
        .filter(|set| !config::set_file(config, set).exists())
    {
        say!("careful: config.toml has {gone} in auto-update-sets, but you have no set {gone}");
    }
    if games.is_empty() {
        say!("no sets of mods yet; `modset add SET MOD` starts one");
    }
    let only = only.unwrap_or_default().to_lowercase();
    for (game, sets) in games
        .iter()
        .filter(|(game, _)| game.to_lowercase().contains(&only))
    {
        say!("{game}");
        for (set, applied) in sets {
            let applied = if *applied { " (applied)" } else { "" };
            let updates = by_itself.contains(set);
            let updates = if updates { " (updates by itself)" } else { "" };
            say!("  {set}{applied}{updates}");
            if let Some(why) = held.get(&set.to_string()) {
                say!(
                    "    couldn't update by itself, so run `modset update {set}` and `modset apply {set}`: {why}"
                );
            }
            for id in config::set(config, set)?.manifest.requires.keys() {
                say!("    {id}");
            }
        }
    }
    Ok(())
}

fn name(place: Option<GamePlace>, steam: &BTreeMap<AppId, Game>) -> String {
    match place {
        Some(GamePlace::Steam(app)) => match steam.get(&app) {
            Some(game) => game.name.clone(),
            None => format!("{app} (not installed)"),
        },
        Some(GamePlace::Path(path)) => path.canonicalize().unwrap_or(path).display().to_string(),
        None => "Not for a game yet".to_owned(),
    }
}

/// Whether it's the last set applied to its game.
fn is_applied(set: &SetName, place: &GamePlace, steam: &BTreeMap<AppId, Game>) -> bool {
    let game = game::locate(set, place.clone(), steam);
    let state = game.and_then(|game| state::load(&game));
    state.is_ok_and(|state| state.set.as_ref() == Some(set))
}
