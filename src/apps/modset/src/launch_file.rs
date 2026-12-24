//! Launch options in `localconfig.vdf`, where Steam keeps them for each player. Steam reads it
//! when it starts and writes it when it stops, so it can only be edited in between.

use crate::app_id::AppId;
use crate::game_dir;
use crate::vdf::{self, What};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

const APPS: [&str; 5] = ["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"];
const KEY: &str = "LaunchOptions";
/// What to take off a Steam ID to get the name of that player's folder.
const FIRST_ID: u64 = 76_561_197_960_265_728;

pub fn read(steam: &Path, app: AppId) -> Result<String> {
    let text = std::fs::read_to_string(file(steam)?)?;
    Ok(find(&text, app)?
        .option
        .map(|(_, now)| now)
        .unwrap_or_default())
}

/// Keeps a copy of the file as it was, next to it.
pub fn write(steam: &Path, app: AppId, option: &str) -> Result<()> {
    let file = file(steam)?;
    let before = std::fs::read_to_string(&file)?;
    let after = with(&before, app, option)?;
    std::fs::write(file.with_extension("vdf.modset-backup"), &before)?;
    game_dir::replace(&file, after.as_bytes(), false)
}

/// Of the player who last logged in.
fn file(steam: &Path) -> Result<PathBuf> {
    let logins = std::fs::read_to_string(steam.join("config/loginusers.vdf"))
        .context("nobody has logged in to Steam")?;
    let player = last_player(&logins)?.context("nobody has logged in to Steam")?;
    let folder = player.checked_sub(FIRST_ID).context("an odd Steam ID")?;
    let userdata = steam.join("userdata").join(folder.to_string());
    Ok(userdata.join("config/localconfig.vdf"))
}

fn last_player(logins: &str) -> Result<Option<u64>> {
    let mut last: Option<((bool, u64), u64)> = None;
    let entries = vdf::read(logins)?;
    let players = entries
        .iter()
        .filter_map(|entry| match (&entry.what, entry.within.as_slice()) {
            (What::End, [_, id]) => id.parse::<u64>().ok(),
            (What::End | What::Value(..), _) => None,
        });
    for player in players {
        let get = |name: &str| {
            entries.iter().find_map(|entry| match &entry.what {
                What::Value(key, value)
                    if key.eq_ignore_ascii_case(name)
                        && vdf::is_within(entry, &["users", &player.to_string()]) =>
                {
                    Some(value.as_str())
                }
                What::Value(..) | What::End => None,
            })
        };
        let when = get("timestamp").and_then(|t| t.parse().ok()).unwrap_or(0);
        let rank = (get("MostRecent") == Some("1"), when);
        if last.is_none_or(|(best, _)| rank > best) {
            last = Some((rank, player));
        }
    }
    Ok(last.map(|(_, player)| player))
}

/// Lines in the file.
#[derive(Default)]
struct Found {
    option: Option<(usize, String)>,
    game_ends: Option<usize>,
    apps_end: Option<usize>,
}

fn find(text: &str, app: AppId) -> Result<Found> {
    let id = app.0.to_string();
    let game: Vec<&str> = APPS.into_iter().chain([id.as_str()]).collect();
    let mut found = Found::default();
    for entry in vdf::read(text)? {
        let in_game = vdf::is_within(&entry, &game);
        match &entry.what {
            What::Value(key, value) if in_game && key.eq_ignore_ascii_case(KEY) => {
                found.option = Some((entry.line, value.clone()));
            }
            What::End if in_game => found.game_ends = Some(entry.line),
            What::End if vdf::is_within(&entry, &APPS) => found.apps_end = Some(entry.line),
            What::Value(..) | What::End => {}
        }
    }
    Ok(found)
}

/// The file with only that game's option changed.
fn with(text: &str, app: AppId, option: &str) -> Result<String> {
    if option.contains(['\n', '\r']) {
        bail!("a launch option has to be one line");
    }
    let found = find(text, app)?;
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let line = format!("\t\t\t\t\t\t\"{KEY}\"\t\t{}{end}", vdf::quote(option));
    let game = format!(
        "\t\t\t\t\t\"{}\"{end}\t\t\t\t\t{{{end}{line}\t\t\t\t\t}}{end}",
        app.0
    );
    // Where it goes, whether instead of the line there, and what.
    let (at, instead, new) = match (found.option, found.game_ends, found.apps_end) {
        (Some((at, _)), _, _) => (at, true, line),
        (None, Some(at), _) => (at, false, line),
        (None, None, Some(at)) => (at, false, game),
        (None, None, None) => bail!("it has no games in it"),
    };
    let mut after = String::new();
    for (number, old) in text.split_inclusive('\n').enumerate() {
        if number == at {
            after.push_str(&new);
        }
        if number != at || !instead {
            after.push_str(old);
        }
    }
    let now = find(&after, app)?.option.map(|(_, now)| now);
    if now.as_deref() != Some(option) {
        bail!("editing it didn't work out");
    }
    Ok(after)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(games: &str) -> String {
        format!(
            "\"UserLocalConfigStore\"\n{{\n\t\"Software\"\n\t{{\n\t\t\"Valve\"\n\t\t{{\n\t\t\t\"Steam\"\n\t\t\t{{\n\t\t\t\t\"apps\"\n\t\t\t\t{{\n{games}\t\t\t\t}}\n\t\t\t}}\n\t\t}}\n\t}}\n\t\"x\"\t\t\"\\\"\"\n}}\n"
        )
    }
    fn game(id: u32, lines: &str) -> String {
        format!("\t\t\t\t\t\"{id}\"\n\t\t\t\t\t{{\n{lines}\t\t\t\t\t}}\n")
    }
    const OPTION: &str = "WINEDLLOVERRIDES=\"a=n,b\" %command%";
    const WRITTEN: &str =
        "\t\t\t\t\t\t\"LaunchOptions\"\t\t\"WINEDLLOVERRIDES=\\\"a=n,b\\\" %command%\"\n";

    #[test]
    fn changes_only_that_games_option() -> Result<()> {
        let other = game(2, "\t\t\t\t\t\t\"LaunchOptions\"\t\t\"mine\"\n");
        let played = "\t\t\t\t\t\t\"Playtime\"\t\t\"5\"\n";
        let old = "\t\t\t\t\t\t\"LaunchOptions\"\t\t\"old\"\n";
        let after = config(&(other.clone() + &game(1, &(played.to_owned() + WRITTEN))));
        for before in [
            config(&(other.clone() + &game(1, &(played.to_owned() + old)))),
            config(&(other.clone() + &game(1, played))),
        ] {
            assert_eq!(with(&before, AppId(1), OPTION)?, after);
        }
        assert_eq!(
            find(&after, AppId(1))?.option.map(|o| o.1).as_deref(),
            Some(OPTION)
        );
        let new = config(&(other.clone() + &game(1, WRITTEN)));
        assert_eq!(
            with(&config(&other), AppId(1), OPTION)?,
            new,
            "never played"
        );
        assert!(with("\"x\"\n{\n}\n", AppId(1), OPTION).is_err());
        Ok(())
    }

    #[test]
    fn last_to_log_in() -> Result<()> {
        let user = |id: u64, rest: &str| format!("\"{id}\"\n{{\n{rest}\n}}\n");
        let users = |all: &str| format!("\"users\"\n{{\n{all}}}\n");
        let (old, new) = (
            user(7, "\"timestamp\" \"1\""),
            user(8, "\"timestamp\" \"2\""),
        );
        assert_eq!(last_player(&users(&(new.clone() + &old)))?, Some(8));
        let marked = user(9, "\"mostrecent\" \"1\"\n\"Timestamp\" \"0\"");
        assert_eq!(last_player(&users(&(marked + &new)))?, Some(9));
        assert_eq!(last_player(&users(""))?, None);
        Ok(())
    }
}
