//! `modset game …` and `modset set …`: the player's files, without touching any game.

use crate::args::{Manage, Task};
use crate::config::{self, ModList};
use crate::edit;
use crate::manifest::Manifest;
use crate::package_id::PackageId;
use crate::{edit_game, edit_set};
use anyhow::Result;
use std::path::Path;

pub fn run(Manage { task, config }: &Manage) -> Result<()> {
    match task {
        Task::GameList => games(config),
        Task::GameAdd(game, package) => {
            let file = config::list_file(config, game);
            edit::file::<ModList>(&file, |list| edit_game::add(list, package))?;
            say!("{game} has {package}; run `modset apply {game}` to install it");
            Ok(())
        }
        Task::GameRemove(game, package) => {
            let file = config::list_file(config, game);
            edit::file::<ModList>(&file, |list| edit_game::remove(list, package))?;
            say!("{game} doesn't list {package} now; run `modset apply {game}` to remove it");
            Ok(())
        }
        Task::GameUse(game, set) => {
            if let PackageId::Set(name) = set {
                config::set(config, name)?; // before naming one that can't be used
            }
            edit::file::<ModList>(&config::list_file(config, game), |list| {
                edit_game::use_set(list, set);
                Ok(())
            })?;
            let set = edit_game::set_name(set);
            say!("{game} uses {set}; run `modset apply {game}` to switch");
            Ok(())
        }
        Task::SetList => sets(config),
        Task::SetAdd(set, package) => {
            let file = config::set_file(config, set);
            edit::file::<Manifest>(&file, |text| edit_set::add(text, set, package))?;
            say!("{set} has {package}; run `modset apply` if a game uses it");
            Ok(())
        }
        Task::SetRemove(set, package) => {
            let file = config::set_file(config, set);
            edit::file::<Manifest>(&file, |text| edit_set::remove(text, package))?;
            say!("{set} doesn't have {package} now; run `modset apply` if a game uses it");
            Ok(())
        }
    }
}

fn games(config: &Path) -> Result<()> {
    for game in config::games(config)? {
        let list = config::list(config, &game)?;
        let set = list.set.as_ref().map(edit_game::set_name);
        say!(
            "{game}: {}",
            set.map_or("no set".to_owned(), |set| format!("uses {set}"))
        );
        for (id, choice) in &list.mods {
            say!("  {id}{}", if choice.enabled { "" } else { " (off)" });
        }
    }
    Ok(())
}

fn sets(config: &Path) -> Result<()> {
    for name in config::sets(config)? {
        let set = config::set(config, &name)?;
        say!("{name}: {}", set.manifest.description);
        for id in set.manifest.requires.keys() {
            say!("  {id}");
        }
    }
    Ok(())
}
