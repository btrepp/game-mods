//! `modset launch`, which Steam runs in place of the game: starts it with the mods that were applied.

use crate::app_id::AppId;
use crate::game::Game;
use crate::layers;
use crate::state::{self, State};
use crate::steam;
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::process::{Command, Stdio};

/// What Steam puts the game's own command in place of.
const GAME: &str = "%command%";

/// That command in a shell script which has it as its arguments.
const WHOLE: &str = "\"$@\"";

/// `game` is the game's own command. Only comes back if it couldn't be started.
pub fn run(game: &[String]) -> Result<()> {
    let failed = prepare(game).and_then(|(command, _in_use)| become_it(command));
    failed.inspect_err(|e| show(&format!("modset didn't start the game: {e:#}")))
}

fn prepare(words: &[String]) -> Result<(Command, Option<File>)> {
    let Some((program, args)) = words.split_first() else {
        bail!("`modset launch` goes in a game's Steam launch options, as: modset launch {GAME}");
    };
    let game = this_game()?;
    let state = state::load(&game)?;
    let layered = state.set.is_some() && state.overlay;
    let in_use = layered.then(|| layers::take(&game)).transpose()?;
    let mut command = if layered {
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
    Ok((command, in_use))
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
