//! The command line.

use crate::config;
use crate::dirs;
use crate::list_name::ListName;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use steam_input::endpoint::{Endpoint, default_endpoint};

const USAGE: &str =
    "usage: modset <plan|apply|update> [GAME…] [--config DIR] [--steam DIR] [--cdp HOST:PORT]
       modset use GAME [SET] [--config DIR]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Update,
}

pub enum Asked {
    Run(Args),
    Use(Use),
}

/// Switch a game to a set, or say which it could use.
pub struct Use {
    pub game: ListName,
    pub set: Option<PackageId>,
    pub config: PathBuf,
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

pub fn parse(mut argv: impl Iterator<Item = String>) -> Result<Asked> {
    let command = match argv.next().as_deref() {
        Some("plan") => Some(Command::Plan),
        Some("apply") => Some(Command::Apply),
        Some("update") => Some(Command::Update),
        Some("use") => None,
        Some(other) => bail!("unknown command {other:?}\n{USAGE}"),
        None => bail!(USAGE),
    };
    let (mut names, mut config, mut steam, mut cdp) = (Vec::new(), None, None, None);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--config" => config = Some(argv.next().context("--config needs a folder")?.into()),
            "--steam" => steam = Some(argv.next().context("--steam needs a folder")?.into()),
            "--cdp" => cdp = Some(argv.next().context("--cdp needs host:port")?.parse()?),
            flag if flag.starts_with('-') => bail!("unknown option {flag:?}\n{USAGE}"),
            _ => names.push(arg),
        }
    }
    let config = config.map_or_else(dirs::config, Ok)?;
    let Some(command) = command else {
        return switch(names, config).map(Asked::Use);
    };
    // With another Steam folder, the running Steam isn't the one meant.
    if cdp.is_none() && steam.is_none() {
        cdp = Some(default_endpoint()?);
    }
    let games = names.into_iter().map(ListName::try_from);
    Ok(Asked::Run(Args {
        command,
        games: games.collect::<Result<_>>()?,
        config,
        steam,
        cdp,
    }))
}

fn switch(names: Vec<String>, config: PathBuf) -> Result<Use> {
    let mut names = names.into_iter();
    let (Some(game), set, None) = (names.next(), names.next(), names.next()) else {
        bail!(USAGE)
    };
    Ok(Use {
        game: game.try_into()?,
        set: set.map(config::set_id).transpose()?,
        config,
    })
}
