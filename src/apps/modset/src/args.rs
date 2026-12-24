//! The command line.

use crate::config;
use crate::dirs;
use crate::list_name::ListName;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use steam_input::endpoint::{Endpoint, default_endpoint};

pub const USAGE: &str = "usage: modset COMMAND [--config DIR]

Make games match their lists: all games, or the ones you name
  plan [GAME…]            show what would change
  apply [GAME…]           change it
  update [GAME…]          pick the newest releases, for the next apply
                          (these also take --steam DIR and --cdp HOST:PORT)

Change a game's list
  game list
  game add GAME MOD
  game remove GAME MOD
  game use GAME SET       switch to a set of mods

Change a set
  set list
  set add SET MOD
  set remove SET MOD

A MOD is where it is, like github:owner/repo or https://…";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Update,
}

pub enum Asked {
    Run(Args),
    Manage(Manage),
    Help,
}

/// Something to do to the player's own files.
pub struct Manage {
    pub task: Task,
    pub config: PathBuf,
}

pub enum Task {
    GameList,
    GameAdd(ListName, PackageId),
    GameRemove(ListName, PackageId),
    GameUse(ListName, PackageId),
    SetList,
    SetAdd(ListName, PackageId),
    SetRemove(ListName, PackageId),
}

pub struct Args {
    pub command: Command,
    /// All games with a list when empty.
    pub games: Vec<ListName>,
    pub config: PathBuf,
    /// Steam's folder; looked for in the usual places when absent.
    pub steam: Option<PathBuf>,
    /// The running Steam's debug interface, for launch options.
    pub cdp: Option<Endpoint>,
}

pub fn parse(argv: impl Iterator<Item = String>) -> Result<Asked> {
    let mut argv = argv.peekable();
    let help = |arg: &String| ["help", "--help", "-h"].contains(&arg.as_str());
    if argv.peek().is_none_or(help) {
        return Ok(Asked::Help);
    }
    let (words, options) = split(argv)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let config = options.config.map_or_else(dirs::config, Ok)?;
    let (command, games) = match words.as_slice() {
        ["plan", games @ ..] => (Command::Plan, games),
        ["apply", games @ ..] => (Command::Apply, games),
        ["update", games @ ..] => (Command::Update, games),
        words => {
            let task = task(words)?;
            return Ok(Asked::Manage(Manage { task, config }));
        }
    };
    // With another Steam folder, the running Steam isn't the one meant.
    let cdp = match (options.cdp, &options.steam) {
        (None, None) => Some(default_endpoint()?),
        (cdp, _) => cdp,
    };
    Ok(Asked::Run(Args {
        command,
        games: games.iter().map(|game| name(game)).collect::<Result<_>>()?,
        config,
        steam: options.steam,
        cdp,
    }))
}

fn task(words: &[&str]) -> Result<Task> {
    let id = |text: &str| PackageId::try_from(text.to_owned());
    Ok(match words {
        ["game", "list"] => Task::GameList,
        ["game", "add", game, package] => Task::GameAdd(name(game)?, id(package)?),
        ["game", "remove", game, package] => Task::GameRemove(name(game)?, id(package)?),
        ["game", "use", game, set] => {
            Task::GameUse(name(game)?, config::set_id((*set).to_owned())?)
        }
        ["set", "list"] => Task::SetList,
        ["set", "add", set, package] => Task::SetAdd(name(set)?, id(package)?),
        ["set", "remove", set, package] => Task::SetRemove(name(set)?, id(package)?),
        [] => bail!(USAGE),
        words => bail!("there's no `modset {}`\n\n{USAGE}", words.join(" ")),
    })
}

fn name(text: &str) -> Result<ListName> {
    text.to_owned().try_into()
}

#[derive(Default)]
struct Options {
    config: Option<PathBuf>,
    steam: Option<PathBuf>,
    cdp: Option<Endpoint>,
}

/// Options can go anywhere.
fn split(mut argv: impl Iterator<Item = String>) -> Result<(Vec<String>, Options)> {
    let (mut words, mut options) = (Vec::new(), Options::default());
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--config" => {
                options.config = Some(argv.next().context("--config needs a folder")?.into());
            }
            "--steam" => {
                options.steam = Some(argv.next().context("--steam needs a folder")?.into());
            }
            "--cdp" => {
                options.cdp = Some(argv.next().context("--cdp needs host:port")?.parse()?);
            }
            flag if flag.starts_with('-') => bail!("unknown option {flag:?}\n\n{USAGE}"),
            _ => words.push(arg),
        }
    }
    Ok((words, options))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands() {
        let parse = |line: &str| {
            let words = format!("{line} --config /c");
            parse(words.split_whitespace().map(str::to_owned))
        };
        for good in [
            "help",
            "plan",
            "apply a b --steam /s",
            "game list",
            "game add a github:a/b#c",
            "game use a vr",
            "game use a github:a/b",
            "set add vr set:base",
            "set remove vr https://a.b/c.zip",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            "add a github:a/b",
            "game",
            "game add a",
            "game add a b",
            "set use a b",
            "plan ../a",
            "plan --what",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
