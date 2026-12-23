//! The game folders to update, and the packages each one gets.

use crate::app_id::AppId;
use crate::config::Overrides;
use crate::dependency::Dependency;
use crate::game::Game;
use crate::game_id::GameId;
use crate::index::{self, Index};
use crate::resolve::Packages;
use crate::state;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// By real folder, so no folder is updated twice.
pub type Targets = BTreeMap<PathBuf, (Game, Packages)>;

pub fn find(
    wanted: BTreeMap<GameId, Packages>,
    index: &Index,
    overrides: &Overrides,
    steam: &BTreeMap<AppId, Game>,
) -> Result<Targets> {
    let mut targets = Targets::new();
    for (id, packages) in wanted {
        let game = locate(&id, index, overrides, steam)?;
        let dir = game
            .dir
            .canonicalize()
            .with_context(|| format!("{id}: {}", game.dir.display()))?;
        if let Some((other, _)) = targets.insert(dir, (game, packages)) {
            bail!("{id} and {} are the same folder", other.name);
        }
    }
    // Games with no mods listed any more, but with modset's files still in them.
    let folders = overrides.iter().filter_map(|(id, dir)| match id {
        Dependency::Game(id) => Some(in_folder(id, dir)),
        Dependency::Package(_) => None,
    });
    for game in steam
        .values()
        .cloned()
        .chain(folders)
        .filter(|g| g.dir.join(state::FILE).exists())
    {
        targets
            .entry(game.dir.canonicalize()?)
            .or_insert((game, Packages::new()));
    }
    Ok(targets)
}

/// The override folder if there is one, else where the store in the index put it.
fn locate(
    id: &GameId,
    index: &Index,
    overrides: &Overrides,
    steam: &BTreeMap<AppId, Game>,
) -> Result<Game> {
    if let Some(dir) = overrides.get(&Dependency::Game(id.clone())) {
        return Ok(in_folder(id, dir));
    }
    let recipe = index::game(index, id).with_context(|| id.to_string())?;
    let app = recipe
        .steam
        .with_context(|| format!("{id} isn't on Steam: override it with its folder"))?;
    let game = steam.get(&app).cloned();
    game.with_context(|| {
        format!(
            "{} ({app}) isn't installed; if it's from elsewhere, override {id} with its folder",
            recipe.name
        )
    })
}

fn in_folder(id: &GameId, dir: &Path) -> Game {
    Game {
        name: id.to_string(),
        dir: dir.to_owned(),
        steam_build: None,
    }
}
