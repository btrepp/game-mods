//! The command line.

use crate::config;
use crate::dirs;
use crate::list_name::ListName;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use steam_input::endpoint::{Endpoint, default_endpoint};

pub const USAGE: &str = "usage: modset COMMAND [--config DIR]

The set a game uses
  add GAME MOD            put a mod in it
  remove GAME MOD         take it out
  plan GAME               show what apply would change
  apply GAME              make the game match it
  update GAME             pick the newest releases, for the next apply
                          (the last three also take --steam DIR and --cdp HOST:PORT)

Games
  game list
  game use GAME SET       switch to another set of mods

Sets
  set list
  set add SET MOD         makes the set if need be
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
    /// To or from the set that a game uses.
    Add(ListName, PackageId),
    Remove(ListName, PackageId),
    GameList,
    GameUse(ListName, PackageId),
    SetList,
    SetAdd(ListName, PackageId),
    SetRemove(ListName, PackageId),
}

pub struct Args {
    pub command: Command,
    pub game: ListName,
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
    let (command, game) = match words.as_slice() {
        ["plan", game] => (Command::Plan, name(game)?),
        ["apply", game] => (Command::Apply, name(game)?),
        ["update", game] => (Command::Update, name(game)?),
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
        game,
        config,
        steam: options.steam,
        cdp,
    }))
}

fn task(words: &[&str]) -> Result<Task> {
    let id = |text: &str| PackageId::try_from(text.to_owned());
    Ok(match words {
        ["game", "list"] => Task::GameList,
        ["add", game, package] => Task::Add(name(game)?, id(package)?),
        ["remove", game, package] => Task::Remove(name(game)?, id(package)?),
        ["game", "use", game, set] => {
            Task::GameUse(name(game)?, config::set_id((*set).to_owned())?)
        }
        ["set", "list"] => Task::SetList,
        ["set", "add", set, package] => Task::SetAdd(name(set)?, id(package)?),
        ["set", "remove", set, package] => Task::SetRemove(name(set)?, id(package)?),
        [] => bail!(USAGE),
        [only @ ("plan" | "apply" | "update")] => {
            bail!("{only} which game? See `modset game list`")
        }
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
            "plan a",
            "apply a --steam /s",
            "game list",
            "add a github:a/b#c",
            "game use a vr",
            "game use a github:a/b",
            "set add vr set:base",
            "set remove vr https://a.b/c.zip",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            "plan",
            "apply a b",
            "game",
            "add a",
            "add a b",
            "set use a b",
            "plan ../a",
            "plan a --what",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
