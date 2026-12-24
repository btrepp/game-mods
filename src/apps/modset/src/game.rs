//! A game's folder, and whether packages can go in it.

use crate::app_id::AppId;
use crate::choice::GamePlace;
use crate::config::ModList;
use crate::dest::{Dest, Root};
use crate::dirs;
use crate::game_id::GameId;
use crate::lock::Lock;
use crate::manifest::Package;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    /// `%LOCALAPPDATA%` as the game sees it, whether or not it's there yet.
    pub local_app_data: Option<PathBuf>,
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
    let listed = list.target.clone();
    Ok(match (mods, listed) {
        (Some(app), Some(GamePlace::Steam(listed))) if app != listed => {
            bail!("its mods are for {app}, not {listed}")
        }
        (Some(app), None) => Some(GamePlace::Steam(app)),
        (_, Some(listed)) => Some(listed),
        (None, None) if packages.is_empty() => lock.target.clone(),
        (None, None) => None,
    })
}

pub fn locate(id: &GameId, place: GamePlace, steam: &BTreeMap<AppId, Game>) -> Result<Game> {
    match place {
        GamePlace::Path(path) => {
            let dir = dirs::full(&path).with_context(|| path.display().to_string())?;
            let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            Ok(Game { name: id.to_string(), dir, local_app_data, steam: None })
        }
        GamePlace::Steam(app) => steam.get(&app).cloned().with_context(|| {
            format!("Steam doesn't have {app} installed; if it's elsewhere, put target = {{ path = \"…\" }} at the top")
        }),
    }
}

/// The folder that a kind of destination is in.
pub fn root(game: &Game, root: Root) -> Result<&Path> {
    match root {
        Root::Game => Ok(&game.dir),
        Root::LocalAppData => game
            .local_app_data
            .as_deref()
            .context("modset only knows where a game keeps its app data if it's from Steam"),
    }
}

/// Stops if a folder isn't there yet. Proton makes its own, and has to be first.
pub fn check_roots<'a>(game: &Game, dests: impl Iterator<Item = &'a Dest>) -> Result<()> {
    let roots: BTreeSet<Root> = dests.map(|dest| dest.root).collect();
    for kind in roots {
        if !root(game, kind)?.is_dir() {
            bail!("start the game once first, so that it has its settings folders");
        }
    }
    Ok(())
}

/// Stops if a package can't work here.
pub fn check(game: &Game, packages: &Packages) -> Result<()> {
    for (id, Package { manifest, .. }) in packages {
        let missing = |path: &&RelPath| !game.dir.join(path.as_str()).exists();
        if let Some(missing) = manifest.target.has.iter().find(missing) {
            bail!("{id} needs {missing}, which this build of the game doesn't have");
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
            local_app_data: None,
            steam: build.map(|build| InSteam {
                app: AppId(1),
                build,
            }),
        };
        assert!(is_updated(&game(Some(2)), Some(1)));
        assert!(!is_updated(&game(Some(1)), Some(1)));
        assert!(!is_updated(&game(Some(1)), None), "never applied");
        assert!(!is_updated(&game(None), Some(1)), "not from Steam");
    }
}
