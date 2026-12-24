//! The command line.

use crate::dirs;
use crate::package_id::PackageId;
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use steam_input::endpoint::{Endpoint, default_endpoint};

pub const USAGE: &str = "usage: modset COMMAND [--config DIR] [--steam DIR] [--cdp HOST:PORT]

  list [GAME]       show your sets of mods by game, and which are applied
  add SET MOD       put a mod in a set, and make the set if need be
  remove SET MOD    take it out
  plan SET          show what apply would change
  apply SET         make the game match the set, instead of any other
  unapply SET       take its mods out of the game, but keep the set
  update SET        pick the newest releases, for the next apply

A MOD is where it is, like github:owner/repo or https://…";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Unapply,
    Update,
}

pub enum Asked {
    Run(Args),
    Manage(Manage),
    Help,
}

/// Something to do with the player's own files.
pub struct Manage {
    pub task: Task,
    pub config: PathBuf,
    pub steam: Option<PathBuf>,
}

pub enum Task {
    /// Only for games with this in their name.
    List(Option<String>),
    Add(SetName, PackageId),
    Remove(SetName, PackageId),
}

pub struct Args {
    pub command: Command,
    pub set: SetName,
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
    let (command, set) = match words.as_slice() {
        ["plan", set] => (Command::Plan, name(set)?),
        ["apply", set] => (Command::Apply, name(set)?),
        ["unapply", set] => (Command::Unapply, name(set)?),
        ["update", set] => (Command::Update, name(set)?),
        words => {
            let task = task(words)?;
            let steam = options.steam;
            return Ok(Asked::Manage(Manage {
                task,
                config,
                steam,
            }));
        }
    };
    // With another Steam folder, the running Steam isn't the one meant.
    let cdp = match (options.cdp, &options.steam) {
        (None, None) => Some(default_endpoint()?),
        (cdp, _) => cdp,
    };
    Ok(Asked::Run(Args {
        command,
        set,
        config,
        steam: options.steam,
        cdp,
    }))
}

fn task(words: &[&str]) -> Result<Task> {
    let id = |text: &str| PackageId::try_from(text.to_owned());
    Ok(match words {
        ["list"] => Task::List(None),
        ["list", game] => Task::List(Some((*game).to_owned())),
        ["add", set, package] => Task::Add(name(set)?, id(package)?),
        ["remove", set, package] => Task::Remove(name(set)?, id(package)?),
        [] => bail!(USAGE),
        [only @ ("plan" | "apply" | "unapply" | "update")] => {
            bail!("{only} which set? See `modset list`")
        }
        words => bail!("there's no `modset {}`\n\n{USAGE}", words.join(" ")),
    })
}

fn name(text: &str) -> Result<SetName> {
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
            "list",
            "list pragmata",
            "plan a",
            "apply a --steam /s",
            "add a github:a/b#c",
            "add a set:base",
            "remove a https://a.b/c.zip",
            "unapply a",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            "plan",
            "apply a b",
            "use a b",
            "add a",
            "add a b",
            "plan ../a",
            "plan a --what",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
