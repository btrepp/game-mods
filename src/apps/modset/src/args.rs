//! The command line.

use crate::bisect::Answer;
use crate::dirs;
use crate::package_id::PackageId;
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

pub const USAGE: &str = "usage: modset COMMAND [--config DIR] [--steam DIR]

  list [GAME]       show your sets of mods by game, and which are applied
  add SET MOD       put a mod in a set, or say its game, and make the set if need be
  remove SET MOD    take it out
  plan SET          show what apply would change
  apply SET         make the game match the set, instead of any other
  unapply SET       take its mods out of the game, but keep the set
  update SET        pick the newest versions, for the next apply
  undo SET          go back to before its last update, for the next apply
  bisect SET        find the version that broke it; modset says what to do
  lock FOLDER [MOD] for making mods: lock the newest of what one needs, or only of MOD
  self-update       get the newest modset
  auto-update       update what's set to update by itself; modset does this once a day
  launch %command%  start the game with its mods; for its Steam launch options

A MOD is where it is, like git+https://github.com/owner/repo#folder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Unapply,
    Update,
    Undo,
    /// Without an answer, start it or say again what to try.
    Bisect(Option<Answer>),
}

pub enum Asked {
    Run(Args),
    Manage(Manage),
    /// Start the game that Steam gives this command for.
    Launch(Vec<String>),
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
    /// Write down the versions that a mod in a folder is made with: the newest, of all or only one of them.
    Lock(PathBuf, Option<PackageId>),
    /// Replace modset itself.
    SelfUpdate,
    /// What modset does by itself each day.
    AutoUpdate,
}

pub struct Args {
    pub command: Command,
    pub set: SetName,
    pub config: PathBuf,
    /// Steam's folder; looked for in the usual places when absent.
    pub steam: Option<PathBuf>,
}

pub fn parse(argv: impl Iterator<Item = String>) -> Result<Asked> {
    let mut argv = argv.peekable();
    let help = |arg: &String| ["help", "--help", "-h"].contains(&arg.as_str());
    if argv.peek().is_none_or(help) {
        return Ok(Asked::Help);
    }
    if argv.next_if(|arg| arg == "launch").is_some() {
        return Ok(Asked::Launch(argv.collect()));
    }
    let (words, options) = split(argv)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let config = options.config.map_or_else(dirs::config, Ok)?;
    let (command, set) = match words.as_slice() {
        ["plan", set] => (Command::Plan, name(set)?),
        ["apply", set] => (Command::Apply, name(set)?),
        ["unapply", set] => (Command::Unapply, name(set)?),
        ["update", set] => (Command::Update, name(set)?),
        ["undo", set] => (Command::Undo, name(set)?),
        ["bisect", set] => (Command::Bisect(None), name(set)?),
        ["bisect", set, answer] => (Command::Bisect(Some(judged(answer)?)), name(set)?),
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
    Ok(Asked::Run(Args {
        command,
        set,
        config,
        steam: options.steam,
    }))
}

fn task(words: &[&str]) -> Result<Task> {
    let id = |text: &str| PackageId::try_from(text.to_owned());
    Ok(match words {
        ["list"] => Task::List(None),
        ["list", game] => Task::List(Some((*game).to_owned())),
        ["add", set, package] => Task::Add(name(set)?, id(package)?),
        ["lock", folder] => Task::Lock(folder.into(), None),
        ["lock", folder, package] => Task::Lock(folder.into(), Some(id(package)?)),
        ["self-update"] => Task::SelfUpdate,
        ["auto-update"] => Task::AutoUpdate,
        ["remove", set, package] => Task::Remove(name(set)?, id(package)?),
        [] => bail!(USAGE),
        [only @ ("plan" | "apply" | "unapply" | "update" | "undo" | "bisect")] => {
            bail!("{only} which set? See `modset list`")
        }
        words => bail!("there's no `modset {}`\n\n{USAGE}", words.join(" ")),
    })
}

fn name(text: &str) -> Result<SetName> {
    text.to_owned().try_into()
}

fn judged(text: &str) -> Result<Answer> {
    match text {
        "good" => Ok(Answer::Good),
        "bad" => Ok(Answer::Bad),
        "stop" => Ok(Answer::Stop),
        _ => bail!("it's good, bad or stop, and not {text:?}"),
    }
}

#[derive(Default)]
struct Options {
    config: Option<PathBuf>,
    steam: Option<PathBuf>,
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
            "add a git+https://a/r#c",
            "add a set:base",
            "remove a git+https://a/r",
            "unapply a",
            "undo a",
            "bisect a",
            "bisect a good",
            "bisect a stop",
            "lock ../mod",
            "lock ../mod git+https://a/r#b",
            "launch proton --what game",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            "plan",
            "lock",
            "undo",
            "bisect",
            "bisect a maybe",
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
