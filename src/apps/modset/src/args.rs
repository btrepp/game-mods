//! The command line.

use crate::dirs;
use crate::list_name::ListName;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use steam_input::endpoint::{Endpoint, default_endpoint};

const USAGE: &str =
    "usage: modset <plan|apply|update> [GAME…] [--config DIR] [--steam DIR] [--cdp HOST:PORT]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Update,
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

pub fn parse(mut argv: impl Iterator<Item = String>) -> Result<Args> {
    let command = match argv.next().as_deref() {
        Some("plan") => Command::Plan,
        Some("apply") => Command::Apply,
        Some("update") => Command::Update,
        Some(other) => bail!("unknown command {other:?}\n{USAGE}"),
        None => bail!(USAGE),
    };
    let (mut games, mut config, mut steam, mut cdp) = (Vec::new(), None, None, None);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--config" => config = Some(argv.next().context("--config needs a folder")?.into()),
            "--steam" => steam = Some(argv.next().context("--steam needs a folder")?.into()),
            "--cdp" => cdp = Some(argv.next().context("--cdp needs host:port")?.parse()?),
            flag if flag.starts_with('-') => bail!("unknown option {flag:?}\n{USAGE}"),
            _ => games.push(ListName::try_from(arg)?),
        }
    }
    let config = config.map_or_else(dirs::config, Ok)?;
    // With another Steam folder, the running Steam isn't the one meant.
    if cdp.is_none() && steam.is_none() {
        cdp = Some(default_endpoint()?);
    }
    Ok(Args {
        command,
        games,
        config,
        steam,
        cdp,
    })
}
