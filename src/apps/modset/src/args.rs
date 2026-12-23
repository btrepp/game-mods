//! The command line.

use crate::dirs;
use crate::game_id::GameId;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

const USAGE: &str = "usage: modset <plan|apply|update> [GAME…] [--config DIR] [--steam DIR]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
    Update,
}

pub struct Args {
    pub command: Command,
    /// All games with a list when empty.
    pub games: Vec<GameId>,
    pub config: PathBuf,
    /// Steam's folder; looked for in the usual places when absent.
    pub steam: Option<PathBuf>,
}

pub fn parse(mut argv: impl Iterator<Item = String>) -> Result<Args> {
    let command = match argv.next().as_deref() {
        Some("plan") => Command::Plan,
        Some("apply") => Command::Apply,
        Some("update") => Command::Update,
        Some(other) => bail!("unknown command {other:?}\n{USAGE}"),
        None => bail!(USAGE),
    };
    let (mut games, mut config, mut steam) = (Vec::new(), None, None);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--config" => config = Some(argv.next().context("--config needs a folder")?.into()),
            "--steam" => steam = Some(argv.next().context("--steam needs a folder")?.into()),
            flag if flag.starts_with('-') => bail!("unknown option {flag:?}\n{USAGE}"),
            _ => games.push(GameId::try_from(arg)?),
        }
    }
    let config = config.map_or_else(dirs::config, Ok)?;
    Ok(Args {
        command,
        games,
        config,
        steam,
    })
}
