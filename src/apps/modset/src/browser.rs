//! Opening a page in the player's browser.

use crate::link::Link;
use anyhow::{Context, Result, bail};
use std::process::{Command, Stdio};

/// Only starts it, as some browsers stay until they're closed.
pub fn open(page: &Link) -> Result<()> {
    // Opening a file could run it.
    if !page.as_str().starts_with("https://") {
        bail!("{page} isn't a web page");
    }
    let mut command = if cfg!(windows) {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    command
        .arg(page.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("opening the browser")?;
    Ok(())
}
