//! A game's folder, and whether packages can go in it.

use crate::app_id::AppId;
use crate::config::ModList;
use crate::game_id::GameId;
use crate::lock::Lock;
use crate::manifest::Package;
use crate::patch::GamePlace;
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

/// Which game the mods are for. An emptied list falls back on the lock.
pub fn which(
    mods: Option<AppId>,
    list: &ModList,
    lock: &Lock,
    packages: &Packages,
) -> Result<Option<GamePlace>> {
    let mods = mods.map(GamePlace::Steam);
    match (mods, &list.game) {
        (Some(mods), Some(listed)) if mods != *listed => bail!(
            "its mods are for {}, not {}; to use another copy of the game, patch it",
            String::from(mods),
            String::from(listed.clone())
        ),
        (Some(place), _) => Ok(Some(place)),
        (None, Some(place)) => Ok(Some(place.clone())),
        (None, None) if packages.is_empty() => Ok(lock.game.clone()),
        (None, None) => Ok(None),
    }
}

pub fn locate(id: &GameId, place: GamePlace, steam: &BTreeMap<AppId, Game>) -> Result<Game> {
    match place {
        GamePlace::Folder(path) => {
            let dir = path.canonicalize().with_context(|| path.display().to_string())?;
            Ok(Game { name: id.to_string(), dir, steam: None })
        }
        GamePlace::Steam(app) => steam.get(&app).cloned().with_context(|| {
            format!("Steam doesn't have {app} installed; if it's elsewhere, add its folder under [patch]")
        }),
    }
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
