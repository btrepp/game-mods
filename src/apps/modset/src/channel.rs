//! Where modset gets newer versions of itself. Anyone can have their own.

use crate::github::{self, Repo};
use crate::link::Link;
use anyhow::{Context, Result};
use serde::Deserialize;

/// The download for this computer. They're the same in every channel.
const FILE: Option<&str> = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some("modset-linux-x64.tar.gz")
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some("modset-windows-x64.zip")
} else if cfg!(target_os = "macos") {
    Some("modset-macos.tar.gz")
} else {
    None
};

/// Invariant: `github:owner/repo`, or a link to a folder without the `/` at its end.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Channel(String);

impl Channel {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for Channel {
    fn default() -> Self {
        Self("github:btrepp/game-mods".to_owned())
    }
}

impl TryFrom<String> for Channel {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let channel = Self(text.trim_end_matches('/').to_owned());
        place(&channel, "modset.zip").with_context(|| {
            format!(
                "{text:?} isn't a channel, like github:owner/repo or https://example.com/modset"
            )
        })?;
        Ok(channel)
    }
}

enum Place {
    Release(Repo),
    File(Link),
}

fn place(channel: &Channel, file: &str) -> Result<Place> {
    let folder = channel.as_str();
    Ok(match folder.strip_prefix("github:") {
        Some(repo) => Place::Release(repo.try_into()?),
        None => Place::File(format!("{folder}/{file}").try_into()?),
    })
}

/// Where the newest modset for this computer is.
pub enum Newest {
    /// Each release has its own link, so one that's known has nothing new.
    Release(Link),
    /// Whatever is there now.
    File(Link),
}

pub fn newest(channel: &Channel) -> Result<Newest> {
    let file = FILE.context("there are no downloads for this kind of computer")?;
    Ok(match place(channel, file)? {
        Place::Release(repo) => Newest::Release(github::newest(&repo, file)?),
        Place::File(url) => Newest::File(url),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_a_repo_or_a_folder() -> Result<()> {
        let at = |text: &str| -> Result<String> {
            Ok(match place(&text.to_owned().try_into()?, "modset-x.zip")? {
                Place::Release(repo) => repo.to_string(),
                Place::File(url) => url.to_string(),
            })
        };
        assert_eq!(at("github:me/mods")?, "me/mods");
        assert_eq!(
            at("https://example.com/beta/")?,
            "https://example.com/beta/modset-x.zip"
        );
        for bad in [
            "me/mods",
            "github:me/mods#other",
            "http://example.com",
            "set:mine",
        ] {
            assert!(at(bad).is_err(), "{bad}");
        }
        assert!(place(&Channel::default(), "modset.zip").is_ok());
        Ok(())
    }
}
