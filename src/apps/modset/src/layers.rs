//! Showing a game its own folder with modset's layered over it, by starting it in bubblewrap.
//! The game's folder itself stays as it is, and nothing else sees the difference. Only on Linux.

use crate::control::Files;
use crate::dirs;
use crate::game::{Game, InSteam};
use crate::state;
use crate::steam_client;
use anyhow::{Context, Result, bail};
use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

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

/// Stops if somebody deleted a game's mods.
pub fn check(game: &Game) -> Result<()> {
    let files = folder(game)?;
    if !files.is_dir() {
        bail!(
            "its mods aren't in {} any more, so apply them again",
            files.display()
        );
    }
    Ok(())
}

/// Taken for as long as this program runs, and what it becomes. Two games in the same
/// layers would spoil them.
pub fn take(game: &Game) -> Result<File> {
    std::fs::create_dir_all(home(game)?)?;
    let file = File::create(home(game)?.join("in-use"))?;
    let since = Instant::now();
    // The last one can still be closing.
    while file.try_lock().is_err() {
        if since.elapsed() > PATIENCE {
            bail!("it's still running");
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    keep_open(&file)?;
    Ok(file)
}

const PATIENCE: Duration = Duration::from_secs(10);

pub fn is_in_use(game: &Game) -> bool {
    let file = home(game).and_then(|home| Ok(File::open(home.join("in-use"))?));
    file.is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}

/// Also in the program that this one becomes.
#[cfg(target_os = "linux")]
fn keep_open(file: &File) -> Result<()> {
    use nix::fcntl::{FcntlArg, FdFlag, fcntl};
    fcntl(file, FcntlArg::F_SETFD(FdFlag::empty()))?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn keep_open(_: &File) -> Result<()> {
    Ok(())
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
