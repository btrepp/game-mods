//! `modset launch`, which Steam runs in place of the game: starts it with the mods that were applied.

use crate::app_id::AppId;
use crate::auto_update;
#[cfg(target_os = "linux")]
use crate::config;
use crate::dirs;
use crate::game::{self, Game};
use crate::layers;
#[cfg(target_os = "linux")]
use crate::lock;
#[cfg(target_os = "linux")]
use crate::popup;
#[cfg(target_os = "linux")]
use crate::set_name::SetName;
use crate::state::{self, State};
use crate::steam;
#[cfg(target_os = "linux")]
use crate::which_set::{self, Choice};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::process::{Command, Stdio};

/// What Steam puts the game's own command in place of.
const GAME: &str = "%command%";

/// That command in a shell script which has it as its arguments.
const WHOLE: &str = "\"$@\"";

/// `game` is the game's own command. Only comes back if it couldn't be started.
pub fn run(game: &[String]) -> Result<()> {
    let failed = prepare(game).and_then(|ready| match ready {
        Some((command, _in_use)) => become_it(command),
        None => Ok(()), // the player changed their mind
    });
    failed.inspect_err(|e| show(&format!("modset didn't start the game: {e:#}")))
}

fn prepare(words: &[String]) -> Result<Option<(Command, File)>> {
    let Some((program, args)) = words.split_first() else {
        bail!("`modset launch` goes in a game's Steam launch options, as: modset launch {GAME}");
    };
    let game = this_game()?;
    // Before `in_use`, which it would keep.
    auto_update::start(&dirs::config()?);
    let in_use = layers::take(&game)?;
    let Some(state) = picked(&game)? else {
        return Ok(None);
    };
    let layered = state.set.is_some() && state.overlay;
    let mut command = if layered {
        layers::check(&game)?;
        layers::command(&game)?
    } else {
        let mut plain = Command::new("env");
        plain.arg("--");
        plain
    };
    let script = in_shell(&state);
    let script = if layered {
        // Steam's own programs let go of `in_use`, so the shell has to stay and keep it.
        Some(format!("{}\nexit $?", script.as_deref().unwrap_or(WHOLE)))
    } else {
        script
    };
    match script {
        Some(script) => command.args(["sh", "-c", &script, "modset"]).args(words),
        None => command.arg(program).args(args),
    };
    Ok(Some((command, in_use)))
}

/// What's applied, after asking the player if there's a choice. `None` is for not starting it.
#[cfg(target_os = "linux")]
fn picked(game: &Game) -> Result<Option<State>> {
    let state = state::load(game)?;
    match which_set::ask(game, &state)? {
        // A changed copy hides the update, and an old program with new files could do anything.
        Choice::Same if !state.changed.is_empty() && game::is_updated(game, state.build) => {
            crate::switch(game, state.set.as_ref(), state.set.as_ref()).context(
                "it has updated, and the mods that change its files have to be applied again",
            )?;
            Ok(Some(state::load(game)?))
        }
        Choice::Same => in_step(game, state).map(Some),
        Choice::DontStart => Ok(None),
        Choice::Other(set, _popup) => {
            crate::switch(game, state.set.as_ref(), set.as_ref())?;
            Ok(Some(state::load(game)?))
        }
    }
}

/// With what a set that updates by itself has got since. If that can't go in, the game starts with what it had.
#[cfg(target_os = "linux")]
fn in_step(game: &Game, state: State) -> Result<State> {
    let Some(set) = state.set.as_ref().filter(|_| state.overlay) else {
        return Ok(state);
    };
    let went = has_newer(set, &state).and_then(|newer| match newer {
        true => crate::switch(game, Some(set), Some(set)),
        false => Ok(()),
    });
    let now = state::load(game)?;
    match went {
        // It's written down before anything changes.
        Err(e) if now != state => Err(e.context(format!("updating {set}"))),
        Err(e) => {
            say!("couldn't update {set}: {e:#}");
            Ok(state)
        }
        Ok(()) => Ok(now),
    }
}

#[cfg(target_os = "linux")]
fn has_newer(set: &SetName, state: &State) -> Result<bool> {
    let config = dirs::config()?;
    if !config::preferences(&config)?.auto_update_sets.contains(set) {
        return Ok(false);
    }
    let lock = lock::load(&config::lock_file(&config, set))?;
    Ok(state.lock != Some(state::lock_digest(&lock.packages)?))
}

#[cfg(not(target_os = "linux"))]
fn picked(game: &Game) -> Result<Option<State>> {
    Ok(Some(state::load(game)?))
}

/// What the mods want run instead of the game's command, which the script gets as its arguments.
fn in_shell(state: &State) -> Option<String> {
    let wanted = state.command.as_ref()?;
    Some(if wanted.contains(GAME) {
        wanted.replace(GAME, WHOLE)
    } else {
        format!("{WHOLE} {wanted}") // as Steam does
    })
}

fn this_game() -> Result<Game> {
    let app = std::env::var("SteamAppId").context("only Steam can run `modset launch`")?;
    let app = AppId(app.parse().context("SteamAppId")?);
    let mut games = steam::installed(None)?;
    games
        .remove(&app)
        .with_context(|| format!("Steam doesn't have {app} installed"))
}

/// Steam has to go on watching the same process.
#[cfg(unix)]
fn become_it(mut command: Command) -> Result<()> {
    use std::os::unix::process::CommandExt as _;
    Err(command.exec()).context("starting the game")
}

#[cfg(not(unix))]
fn become_it(mut command: Command) -> Result<()> {
    let ended = command.status().context("starting the game")?;
    std::process::exit(ended.code().unwrap_or(1))
}

/// In a window, as nobody sees what a program that Steam starts prints.
fn show(text: &str) {
    #[cfg(target_os = "linux")]
    if show_as_the_game(text).is_ok() {
        return;
    }
    let windows = [
        ("zenity", vec!["--error", "--no-markup", "--text", text]),
        ("kdialog", vec!["--error", text]),
        ("notify-send", vec!["modset", text]),
    ];
    for (program, args) in windows {
        let shown = Command::new(program)
            .args(args)
            // Steam's own libraries are for games.
            .env_remove("LD_LIBRARY_PATH")
            .env_remove("LD_PRELOAD")
            .stderr(Stdio::null())
            .status();
        if shown.is_ok() {
            return;
        }
    }
}

/// Game Mode hides any other window behind the one that says it's starting.
#[cfg(target_os = "linux")]
fn show_as_the_game(text: &str) -> Result<()> {
    let app = AppId(std::env::var("SteamAppId")?.parse()?);
    popup::tell(&mut popup::open("modset", app)?, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_game_in_the_command() {
        let script = |command: Option<&str>| {
            in_shell(&State {
                command: command.map(str::to_owned),
                ..State::default()
            })
        };
        assert_eq!(script(None), None);
        assert_eq!(
            script(Some("A=\"x=n,b\" ./m.sh %command% -vr")).as_deref(),
            Some("A=\"x=n,b\" ./m.sh \"$@\" -vr")
        );
        assert_eq!(script(Some("-vr")).as_deref(), Some("\"$@\" -vr"));
    }
}
