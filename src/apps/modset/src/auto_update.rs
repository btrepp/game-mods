//! Newer versions once a day: of modset, unless the player doesn't want that, and of the sets that say so. In the
//! background, so nothing waits for it, and on trouble there's another day.

use crate::config;
use crate::dirs;
use crate::self_update;
use crate::update_sets;
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Only starts it. Whatever goes wrong isn't worth stopping for.
pub fn start(config: &Path) {
    if let Err(e) = if_due(config) {
        say!("couldn't look for a newer modset: {e:#}");
    }
}

fn if_due(config: &Path) -> Result<()> {
    let state = dirs::state()?;
    let state = state.parent().context("no folder for the log")?;
    std::fs::create_dir_all(state)?;
    // What it said, which is also when it last ran.
    let log = state.join("self-update.log");
    let last = log.metadata().and_then(|log| log.modified()).ok();
    if !is_due(last, SystemTime::now()) {
        return Ok(());
    }
    let log = File::create(log)?;
    let own = std::env::current_exe()?.canonicalize()?;
    let mut command = in_background(&own);
    command
        .args(["auto-update", "--config"])
        .arg(config)
        // It isn't the game, whose id says that it's running, and it has no use for what Steam adds.
        .env_remove("SteamAppId")
        .env_remove("LD_PRELOAD")
        .env_remove("LD_LIBRARY_PATH")
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    if cfg!(windows) {
        command.spawn()?;
    } else {
        command.status()?; // of the shell, which doesn't wait
    }
    Ok(())
}

/// modset comes first, and then the new one does the sets, as they can need it.
pub fn run(config: &Path, steam: Option<&Path>) -> Result<()> {
    // Once it's replaced, there's no telling where it was.
    let own = std::env::current_exe()?.canonicalize()?;
    let modset = newer_modset(config, &own);
    let sets = match modset {
        Ok(true) => with_new(&own, config, steam),
        Ok(false) | Err(_) => update_sets::run(config, steam),
    };
    modset.and(sets)
}

/// Whether there was one.
fn newer_modset(config: &Path, own: &Path) -> Result<bool> {
    let preferences = config::preferences(config)?;
    // If it can't, it's for nix, or whatever else installed it.
    if !preferences.auto_update || !self_update::can_replace(own) {
        return Ok(false);
    }
    self_update::run(&preferences.channel)
}

fn with_new(own: &Path, config: &Path, steam: Option<&Path>) -> Result<()> {
    let mut command = Command::new(own);
    command.args(["auto-update", "--config"]).arg(config);
    if let Some(steam) = steam {
        command.arg("--steam").arg(steam);
    }
    if command
        .status()
        .context("starting the new modset")?
        .success()
    {
        Ok(())
    } else {
        bail!("the new modset couldn't update the sets")
    }
}

/// A time in the future is from a clock that was wrong.
fn is_due(last: Option<SystemTime>, now: SystemTime) -> bool {
    last.and_then(|last| now.duration_since(last).ok())
        .is_none_or(|since| since >= DAY)
}

/// On Linux this program becomes the game, which shouldn't have it as a child. So a shell leaves it on its own.
fn in_background(program: &Path) -> Command {
    if cfg!(windows) {
        return Command::new(program);
    }
    let mut command = Command::new("sh");
    command.args(["-c", "\"$@\" &", "modset"]).arg(program);
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_a_day() {
        let now = SystemTime::UNIX_EPOCH + DAY * 100;
        assert!(is_due(None, now));
        assert!(!is_due(Some(now - DAY / 2), now));
        assert!(is_due(Some(now - DAY), now));
        assert!(is_due(Some(now + DAY), now));
    }
}
