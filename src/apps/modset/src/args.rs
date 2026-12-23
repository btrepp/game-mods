//! The command line.

use crate::dirs;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

const USAGE: &str = "usage: modset <plan|apply> [--config FILE] [--steam DIR]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Plan,
    Apply,
}

pub struct Args {
    pub command: Command,
    pub config: PathBuf,
    /// Steam's folder; looked for in the usual places when absent.
    pub steam: Option<PathBuf>,
}

pub fn parse(mut argv: impl Iterator<Item = String>) -> Result<Args> {
    let command = match argv.next().as_deref() {
        Some("plan") => Command::Plan,
        Some("apply") => Command::Apply,
        Some(other) => bail!("unknown command {other:?}\n{USAGE}"),
        None => bail!(USAGE),
    };
    let (mut config, mut steam) = (None, None);
    while let Some(flag) = argv.next() {
        let value = argv.next().map(PathBuf::from);
        match flag.as_str() {
            "--config" => config = Some(value.context("--config needs a file")?),
            "--steam" => steam = Some(value.context("--steam needs a folder")?),
            other => bail!("unknown option {other:?}\n{USAGE}"),
        }
    }
    let config = match config {
        Some(path) => path,
        None => dirs::config()?.join("mods.toml"),
    };
    Ok(Args {
        command,
        config,
        steam,
    })
}
