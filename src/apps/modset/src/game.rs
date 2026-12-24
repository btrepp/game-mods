//! A game's folder, and whether packages can go in it.

use crate::app_data::{self, AppData};
use crate::app_id::AppId;
use crate::choice::{Choices, GamePlace};
use crate::dest::{Dest, Root};
use crate::dirs;
use crate::game_dir;
use crate::layers;
use crate::lock::Lock;
use crate::package_id;
use crate::resolve::{self, Packages};
use crate::set_name::SetName;
use crate::tree::{self, Tree};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    /// Modset's folder over it, if that's where its mods go.
    pub layer: Option<PathBuf>,
    pub app_data: Option<AppData>,
    /// If it came from Steam.
    pub steam: Option<InSteam>,
}

#[derive(Clone, Debug)]
pub struct InSteam {
    pub app: AppId,
    pub build: u32,
    /// Steam's own folder.
    pub root: PathBuf,
}

/// Which game the mods are for. An emptied set falls back on the lock.
pub fn which(overrides: &Choices, lock: &Lock, packages: &Packages) -> Option<GamePlace> {
    match resolve::game(packages) {
        Some((id, facts)) => {
            let path = overrides
                .get(package_id::address(id))
                .and_then(|choice| choice.game_path.clone());
            path.map(GamePlace::Path)
                .or(facts.steam.map(GamePlace::Steam))
        }
        None if resolve::no_mods(packages) => lock.game.clone(),
        None => None,
    }
}

pub fn locate(id: &SetName, place: GamePlace, steam: &BTreeMap<AppId, Game>) -> Result<Game> {
    match place {
        GamePlace::Path(path) => {
            let dir = dirs::full(&path).with_context(|| path.display().to_string())?;
            Ok(Game { name: id.to_string(), dir, layer: None, app_data: app_data::windows(), steam: None })
        }
        GamePlace::Steam(app) => steam.get(&app).cloned().with_context(|| {
            format!("Steam doesn't have {app} installed; if it's elsewhere, give its package a game-path in your set's [override]")
        }),
    }
}

/// The folder that a kind of destination is in.
pub fn root(game: &Game, root: Root) -> Result<Tree> {
    let app_data = || {
        game.app_data
            .as_ref()
            .context("modset only knows where a game keeps its app data if it's from Steam")
    };
    match root {
        Root::Game => Ok(match &game.layer {
            Some(layer) => Tree {
                own: layer.clone(),
                below: Some(game.dir.clone()),
            },
            None => game_dir::plain(&game.dir),
        }),
        Root::LocalAppData => app_data().map(|all| game_dir::plain(&all.local)),
        Root::AppData => app_data().map(|all| game_dir::plain(&all.roaming)),
    }
}

/// How to show where a file is: in full if it's in modset's folder, as nobody would look there.
pub fn place(game: &Game, file: &Dest) -> String {
    let own = root(game, file.root)
        .ok()
        .filter(|tree| tree.below.is_some());
    own.map(|tree| tree::find(&tree, &file.path).own)
        .filter(|own| own.exists())
        .map_or_else(|| file.to_string(), |own| own.display().to_string())
}

/// Stops if a folder isn't there yet. Proton makes its own, and has to be first.
pub fn check_roots<'a>(game: &Game, dests: impl Iterator<Item = &'a Dest>) -> Result<()> {
    let roots: BTreeSet<Root> = dests.map(|dest| dest.root).collect();
    for kind in roots {
        if kind != Root::Game && !root(game, kind)?.own.is_dir() {
            bail!("start the game once first, so that it has its settings folders");
        }
    }
    Ok(())
}

/// Its Steam build, if it's from Steam.
pub fn build(game: &Game) -> Option<u32> {
    game.steam.as_ref().map(|steam| steam.build)
}

/// Whether Steam has updated it since the mods were applied.
pub fn is_updated(game: &Game, applied: Option<u32>) -> bool {
    matches!((applied, build(game)), (Some(then), Some(now)) if then != now)
}

/// Whether it's running. Windows locks the files of one that is, so there it needn't be asked.
pub fn is_running(game: &Game) -> bool {
    if cfg!(target_os = "macos") {
        return runs_on_mac(game);
    }
    if layers::is_in_use(game) {
        return true;
    }
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    // Under Proton the program is Wine's, but Steam says which game it's for.
    let app = game
        .steam
        .as_ref()
        .map(|steam| format!("SteamAppId={}", steam.app.0));
    let ours = |process: &Path| {
        let from_game =
            std::fs::read_link(process.join("exe")).is_ok_and(|exe| exe.starts_with(&game.dir));
        let environ = || std::fs::read(process.join("environ")).unwrap_or_default();
        from_game
            || app.as_ref().is_some_and(|app| {
                environ()
                    .split(|b| *b == 0)
                    .any(|var| var == app.as_bytes())
            })
    };
    processes.flatten().any(|process| ours(&process.path()))
}

/// macOS has no `/proc`, but `ps` gives each program's path.
fn runs_on_mac(game: &Game) -> bool {
    let ps = std::process::Command::new("/bin/ps")
        .args(["-axo", "comm="])
        .output();
    ps.is_ok_and(|ps| {
        String::from_utf8_lossy(&ps.stdout)
            .lines()
            .any(|program| Path::new(program).starts_with(&game.dir))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_a_game_update() {
        let game = |build: Option<u32>| Game {
            name: String::new(),
            dir: PathBuf::new(),
            layer: None,
            app_data: None,
            steam: build.map(|build| InSteam {
                app: AppId(1),
                build,
                root: PathBuf::new(),
            }),
        };
        assert!(is_updated(&game(Some(2)), Some(1)));
        assert!(!is_updated(&game(Some(1)), Some(1)));
        assert!(!is_updated(&game(Some(1)), None), "never applied");
        assert!(!is_updated(&game(None), Some(1)), "not from Steam");
    }
}
