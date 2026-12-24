//! Showing a game its own folder with modset's layered over it, by starting it in bubblewrap.
//! The game's folder itself stays as it is, and nothing else sees the difference. Only on Linux.

use crate::control::Files;
use crate::dirs;
use crate::game::{Game, InSteam};
use crate::state;
use crate::steam_client;
use anyhow::{Context, Result, bail};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Whether a game's mods should be layered, rather than copied into its folder.
pub fn suit(files: Files, game: &Game) -> bool {
    let steam = game.steam.as_ref();
    // Flatpak's Steam can't start modset.
    cfg!(target_os = "linux")
        && files == Files::Overlay
        && steam.is_some_and(|steam| !steam_client::is_flatpak(&steam.root))
}

/// The folder over a game's. There's one for all its sets, as the game may keep saves there too.
pub fn folder(game: &Game) -> Result<PathBuf> {
    Ok(home(game)?.join("files"))
}

fn home(game: &Game) -> Result<PathBuf> {
    Ok(dirs::layers()?.join(state::name(game)?))
}

/// A command that runs what's added to it with the layers. Makes sure first that they work here.
pub fn command(game: &Game) -> Result<Command> {
    let steam = game.steam.as_ref().context("it isn't from Steam")?;
    let (files, work) = (folder(game)?, home(game)?.join("work"));
    std::fs::create_dir_all(&files)?;
    std::fs::create_dir_all(&work)?;
    let mut args: Vec<OsString> = ["--dev-bind", "/", "/", "--overlay-src"]
        .map(Into::into)
        .into();
    args.push(game.dir.clone().into());
    args.push("--overlay".into());
    args.extend([files, work, game.dir.clone()].map(OsString::from));
    let mut trouble = Vec::new();
    for program in programs(steam) {
        let tried = Command::new(&program).args(&args).arg("true").output();
        match tried {
            Ok(ran) if ran.status.success() => {
                let mut command = Command::new(program);
                command.args(args);
                return Ok(command);
            }
            Ok(ran) => trouble.push(String::from_utf8_lossy(&ran.stderr).trim().to_owned()),
            Err(e) => trouble.push(format!("{}: {e}", program.display())),
        }
    }
    bail!(
        "mods can't be layered over the game, unless it's still running: {}",
        trouble.join("; ")
    )
}

/// The system's bubblewrap, then the ones that Steam brings.
fn programs(steam: &InSteam) -> Vec<PathBuf> {
    let in_steam = [
        "steamrt64/pv-runtime/steam-runtime-steamrt/pressure-vessel/libexec/steam-runtime-tools-0/srt-bwrap",
        "ubuntu12_32/steam-runtime/usr/libexec/steam-runtime-tools-0/srt-bwrap",
    ];
    let in_steam = in_steam.map(|path| steam.root.join(path));
    std::iter::once(PathBuf::from("bwrap"))
        .chain(in_steam.into_iter().filter(|path| path.exists()))
        .collect()
}

/// What the game has written there, now that no mods are left.
pub fn leftovers(game: &Game) -> Option<PathBuf> {
    let files = folder(game).ok()?;
    let has_any = |dir: &Path| dir.read_dir().is_ok_and(|mut all| all.next().is_some());
    has_any(&files).then_some(files)
}
