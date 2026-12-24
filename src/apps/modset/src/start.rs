//! `modset launch`, which Steam runs in place of the game: starts it with the mods that were applied.

use crate::app_id::AppId;
use crate::game::Game;
use crate::layers;
use crate::state::{self, State};
use crate::steam;
use anyhow::{Context, Result, bail};
use std::process::{Command, Stdio};

/// What Steam puts the game's own command in place of.
const GAME: &str = "%command%";

/// `game` is the game's own command. Only comes back if it couldn't be started.
pub fn run(game: &[String]) -> Result<()> {
    let failed = match prepare(game) {
        Ok(command) => become_it(command),
        Err(e) => Err(e),
    };
    failed.inspect_err(|e| show(&format!("modset didn't start the game: {e:#}")))
}

fn prepare(words: &[String]) -> Result<Command> {
    let Some((program, args)) = words.split_first() else {
        bail!("`modset launch` goes in a game's Steam launch options, as: modset launch {GAME}");
    };
    let game = this_game()?;
    let state = state::load(&game)?;
    let mut command = match (&state.set, state.overlay) {
        (Some(_), true) => layers::command(&game)?,
        (Some(_), false) | (None, _) => {
            let mut plain = Command::new("env");
            plain.arg("--");
            plain
        }
    };
    match in_shell(&state) {
        Some(script) => command.args(["sh", "-c", &script, "modset"]).args(words),
        None => command.arg(program).args(args),
    };
    Ok(command)
}

/// What the mods want run instead of the game's command, which the script gets as its arguments.
fn in_shell(state: &State) -> Option<String> {
    let wanted = state.command.as_ref()?;
    let whole = "\"$@\"";
    Some(if wanted.contains(GAME) {
        wanted.replace(GAME, whole)
    } else {
        format!("{whole} {wanted}") // as Steam does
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
