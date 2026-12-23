//! A game's folder, and whether packages can go in it.

use crate::app_id::AppId;
use crate::game_id::GameId;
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
    /// If it came from Steam.
    pub steam: Option<InSteam>,
}

#[derive(Clone, Debug)]
pub struct InSteam {
    pub app: AppId,
    pub build: u32,
}

/// The folder in the player's list if it has one, else where Steam put it.
pub fn locate(
    id: &GameId,
    path: Option<&Path>,
    app: Option<AppId>,
    steam: &BTreeMap<AppId, Game>,
) -> Result<Game> {
    if let Some(path) = path {
        let dir = path
            .canonicalize()
            .with_context(|| path.display().to_string())?;
        return Ok(Game {
            name: id.to_string(),
            dir,
            steam: None,
        });
    }
    let app =
        app.context("which game is this? None of its mods say, so add [game] steam = <app ID>")?;
    steam.get(&app).cloned().with_context(|| {
        format!(
            "{app} isn't installed; if the game is from elsewhere, give its folder as [game] path"
        )
    })
}

/// Stops if a package can't work here; only warns about an untested build.
pub fn check(game: &Game, packages: &Packages) -> Result<()> {
    for (id, Package { manifest, .. }) in packages {
        let missing = |path: &&RelPath| !game.dir.join(path.as_str()).exists();
        if let Some(missing) = manifest.needs.iter().find(missing) {
            bail!("{id} needs {missing}, which this build of the game doesn't have");
        }
        if let (Some(tested), Some(steam)) = (manifest.tested_steam_build, game.steam.as_ref())
            && tested != steam.build
        {
            say!(
                "  warning: {id} was tested on Steam build {tested}; this is {}",
                steam.build
            );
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
