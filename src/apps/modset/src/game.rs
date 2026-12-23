//! A game's folder, and whether packages can go in it.

use crate::app_id::AppId;
use crate::config::ModList;
use crate::game_id::GameId;
use crate::index::{self, Index};
use crate::manifest::Package;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    /// Steam's build number, if it came from Steam.
    pub steam_build: Option<u32>,
}

/// The folder in the player's list if it has one, else where the store in the index put it.
pub fn locate(
    id: &GameId,
    list: &ModList,
    index: &Index,
    steam: &BTreeMap<AppId, Game>,
) -> Result<Game> {
    if let Some(folder) = &list.game {
        let dir = folder
            .path
            .canonicalize()
            .with_context(|| folder.path.display().to_string())?;
        return Ok(Game {
            name: id.to_string(),
            dir,
            steam_build: None,
        });
    }
    let game = index::game(index, id)?;
    let app = game
        .steam
        .context("it isn't on Steam: give its folder as [game] path")?;
    steam.get(&app).cloned().with_context(|| {
        format!(
            "{} ({app}) isn't installed; if it's from elsewhere, give its folder as [game] path",
            game.name
        )
    })
}

/// Stops if a package can't work here; only warns about an untested build.
pub fn check(game: &Game, packages: &Packages) -> Result<()> {
    for (id, Package { manifest, .. }) in packages {
        let missing = |path: &&RelPath| !game.dir.join(path.as_str()).exists();
        if let Some(missing) = manifest.install.needs.iter().find(missing) {
            bail!("{id} needs {missing}, which this build of the game doesn't have");
        }
        if let (Some(tested), Some(build)) = (manifest.package.tested_steam_build, game.steam_build)
            && tested != build
        {
            say!("  warning: {id} was tested on Steam build {tested}; this is {build}");
        }
    }
    Ok(())
}

/// Whether a program from the game folder is running (Linux; Windows locks the files).
pub fn is_running(dir: &Path) -> bool {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    processes
        .flatten()
        .any(|p| std::fs::read_link(p.path().join("exe")).is_ok_and(|exe| exe.starts_with(dir)))
}
