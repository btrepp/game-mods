//! The player's games and sets, without touching any game.

use crate::args::{Manage, Task};
use crate::config::{self, ModList};
use crate::edit;
use crate::list_name::ListName;
use crate::manifest::Manifest;
use crate::package_id::PackageId;
use crate::{edit_game, edit_set};
use anyhow::{Result, bail};
use std::path::Path;

pub fn run(Manage { task, config }: &Manage) -> Result<()> {
    match task {
        Task::Add(game, package) => {
            let set = match own_set(config, game)? {
                Some(set) => set,
                None => start(config, game)?,
            };
            set_add(config, &set, package)?;
            say!("run `modset apply {game}` to install it");
        }
        Task::Remove(game, package) => {
            let Some(set) = own_set(config, game)? else {
                bail!("{game} doesn't use a set");
            };
            set_remove(config, &set, package)?;
            say!("run `modset apply {game}` to uninstall it");
        }
        Task::GameList => games(config)?,
        Task::GameUse(game, set) => {
            game_use(config, game, set)?;
            say!("run `modset apply {game}` to switch");
        }
        Task::SetList => sets(config)?,
        Task::SetAdd(set, package) => set_add(config, set, package)?,
        Task::SetRemove(set, package) => set_remove(config, set, package)?,
    }
    Ok(())
}

/// The set that a game uses, which has to be one to change.
fn own_set(config: &Path, game: &ListName) -> Result<Option<ListName>> {
    if !config::list_file(config, game).exists() {
        return Ok(None);
    }
    match config::list(config, game)?.set {
        None => Ok(None),
        Some(PackageId::Set(set)) => Ok(Some(set)),
        Some(pack @ (PackageId::GitHub(_) | PackageId::Link(_))) => bail!(
            "{game} uses {pack}, which isn't yours to change; put it in a set of yours first:\n  \
             modset set add my-{game} {pack}\n  modset game use {game} my-{game}"
        ),
    }
}

/// A game's first set, with the game's name.
fn start(config: &Path, game: &ListName) -> Result<ListName> {
    edit::file::<Manifest>(&config::set_file(config, game), |set| {
        edit_set::start(set, game);
        Ok(())
    })?;
    game_use(config, game, &PackageId::Set(game.clone()))?;
    Ok(game.clone())
}

fn game_use(config: &Path, game: &ListName, set: &PackageId) -> Result<()> {
    if let PackageId::Set(name) = set {
        if !config::set_file(config, name).exists() {
            bail!("you have no set {name}; `modset set add {name} MOD` makes one");
        }
        config::set(config, name)?; // before naming one that can't be used
    }
    edit::file::<ModList>(&config::list_file(config, game), |list| {
        edit_game::use_set(list, set);
        Ok(())
    })?;
    say!("game {game} uses set {}", edit_game::set_name(set));
    Ok(())
}

fn set_add(config: &Path, set: &ListName, package: &PackageId) -> Result<()> {
    edit::file::<Manifest>(&config::set_file(config, set), |text| {
        edit_set::start(text, set);
        edit_set::add(text, package)
    })?;
    say!("set {set} has {package}");
    Ok(())
}

fn set_remove(config: &Path, set: &ListName, package: &PackageId) -> Result<()> {
    edit::file::<Manifest>(&config::set_file(config, set), |text| {
        edit_set::start(text, set);
        edit_set::remove(text, package)
    })?;
    say!("set {set} doesn't have {package} any more");
    Ok(())
}

fn games(config: &Path) -> Result<()> {
    let games = config::games(config)?;
    if games.is_empty() {
        say!("no games yet; `modset add GAME MOD` starts one");
    }
    for game in games {
        let list = config::list(config, &game)?;
        match &list.set {
            Some(set) => say!("{game}: set {}", edit_game::set_name(set)),
            None => say!("{game}: no set"),
        }
        for (id, _) in list.mods.iter().filter(|(_, choice)| choice.enabled) {
            say!("  always: {id}");
        }
    }
    Ok(())
}

fn sets(config: &Path) -> Result<()> {
    let sets = config::sets(config)?;
    if sets.is_empty() {
        say!("no sets yet; `modset set add SET MOD` makes one");
    }
    for name in sets {
        say!("{name}");
        for id in config::set(config, &name)?.manifest.requires.keys() {
            say!("  {id}");
        }
    }
    Ok(())
}
