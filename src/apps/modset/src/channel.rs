//! Where modset gets newer versions of itself. Anyone can have their own.

use crate::github;
use crate::link::Link;
use crate::package_id::{PackageId, Repo};
use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The download for this computer, and what it ends in. They're the same in every channel.
const FILE: Option<(&str, &str)> = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some(("modset-linux-x64", "tar.gz"))
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some(("modset-windows-x64", "zip"))
} else if cfg!(target_os = "macos") {
    Some(("modset-macos", "tar.gz"))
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
        place(&channel, "modset", "zip").with_context(|| {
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

fn place(channel: &Channel, name: &str, ending: &str) -> Result<Place> {
    let folder = channel.as_str();
    if !folder.starts_with("github:") {
        return Ok(Place::File(format!("{folder}/{name}.{ending}").try_into()?));
    }
    match format!("{folder}#{name}").try_into()? {
        PackageId::GitHub(repo) => Ok(Place::Release(repo)),
        PackageId::Git(_) | PackageId::Link(_) | PackageId::Set(_) | PackageId::GameIn(_) => {
            bail!("it should be github:owner/repo")
        }
    }
}

/// Where the newest modset for this computer is.
pub enum Newest {
    /// Each release has its own link, so one that's known has nothing new.
    Release(Link),
    /// Whatever is there now.
    File(Link),
}

pub fn newest(channel: &Channel) -> Result<Newest> {
    let (name, ending) = FILE.context("there are no downloads for this kind of computer")?;
    Ok(match place(channel, name, ending)? {
        Place::Release(repo) => Newest::Release(github::newest(&repo)?.url),
        Place::File(url) => Newest::File(url),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_a_repo_or_a_folder() -> Result<()> {
        let at = |text: &str| -> Result<String> {
            Ok(
                match place(&text.to_owned().try_into()?, "modset-x", "zip")? {
                    Place::Release(repo) => format!("{} {}", repo.path(), repo.package()),
                    Place::File(url) => url.to_string(),
                },
            )
        };
        assert_eq!(at("github:me/mods")?, "me/mods modset-x");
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
        assert!(place(&Channel::default(), "modset", "zip").is_ok());
        Ok(())
    }
}
