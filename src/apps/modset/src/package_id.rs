//! A package's name, which is just where it comes from. There's no central list, and no host
//! is assumed.

use crate::link::Link;
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

const GITHUB: &str = "github:";
const SET: &str = "set:";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum PackageId {
    GitHub(Repo),
    /// An archive or a `modset.toml`.
    Link(Link),
    /// `set:<name>`: the player's own, in `sets/<name>.toml`.
    Set(SetName),
}

/// `github:owner/repo`, or `github:owner/repo#package` for one of several: the newest
/// release with that `.zip`, `.7z` or `.tar.gz`, or that `.toml` if the package is only a `modset.toml`.
///
/// Invariant: every part is a plain name in lowercase. GitHub ignores the case of the owner and
/// repo, and we do for the package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Repo {
    owner: String,
    repo: String,
    package: Option<String>,
}

impl Repo {
    pub fn releases_url(&self) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/releases",
            self.owner, self.repo
        )
    }

    pub fn path(&self) -> String {
        format!("{}/{}", self.owner, self.repo)
    }

    /// The package's name, which its file in a release goes by.
    pub fn package(&self) -> &str {
        self.package.as_ref().unwrap_or(&self.repo)
    }
}

impl TryFrom<String> for PackageId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if let Some(rest) = text.strip_prefix(GITHUB) {
            return Ok(Self::GitHub(
                repo(rest).with_context(|| format!("{text:?}"))?,
            ));
        }
        if let Some(name) = text.strip_prefix(SET) {
            return Ok(Self::Set(name.to_owned().try_into()?));
        }
        match Link::try_from(text.clone()) {
            Ok(link) => Ok(Self::Link(link)),
            Err(_) => {
                bail!("{text:?} doesn't say where it is, like github:owner/repo or https://…")
            }
        }
    }
}

fn repo(text: &str) -> Result<Repo> {
    let (path, package) = match text.split_once('#') {
        Some((path, package)) => (path, Some(package)),
        None => (text, None),
    };
    let (owner, repo) = path
        .split_once('/')
        .context("it should be owner/repo or owner/repo#package")?;
    if ![owner, repo].into_iter().chain(package).all(is_part) {
        bail!("it has a part that isn't a plain name");
    }
    Ok(Repo {
        owner: owner.to_lowercase(),
        repo: repo.to_lowercase(),
        package: package.map(str::to_lowercase),
    })
}

impl From<PackageId> for String {
    fn from(id: PackageId) -> Self {
        id.to_string()
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Link(link) => link.fmt(f),
            Self::Set(name) => write!(f, "{SET}{name}"),
            Self::GitHub(Repo {
                owner,
                repo,
                package: None,
            }) => write!(f, "{GITHUB}{owner}/{repo}"),
            Self::GitHub(Repo {
                owner,
                repo,
                package: Some(package),
            }) => {
                write!(f, "{GITHUB}{owner}/{repo}#{package}")
            }
        }
    }
}

/// A short name for it, to use within a file.
pub fn short(id: &PackageId) -> String {
    match id {
        PackageId::GitHub(repo) => repo.package().to_owned(),
        PackageId::Set(name) => name.to_string(),
        PackageId::Link(link) => {
            let file = link.as_str().rsplit('/').next().unwrap_or_default();
            let name = file.split('.').next().unwrap_or_default();
            if is_part(name) { name } else { "mod" }.to_owned()
        }
    }
}

/// Safe as one part of a path or URL.
pub fn is_part(part: &str) -> bool {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    !part.is_empty() && !part.starts_with('.') && part.chars().all(ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_says_where_it_is() -> Result<()> {
        let name = |s: &str| PackageId::try_from(s.to_owned());
        assert_eq!(
            name("github:BTrepp/Game-Mods#Song")?.to_string(),
            "github:btrepp/game-mods#song"
        );
        assert_eq!(
            name("https://example.com/a.zip")?.to_string(),
            "https://example.com/a.zip"
        );
        for bad in [
            "name",
            "owner/repo",
            "github:a",
            "set:../x",
            "github:a/b/c",
            "github:../x",
            "github:a/b#",
            "github:a/b#c/d",
            "http://example.com/a.zip",
            "https://example.com/a.zip#b",
            "gitlab:a/b",
        ] {
            assert!(name(bad).is_err(), "{bad}");
        }
        let PackageId::GitHub(one) = name("github:a/b")? else {
            bail!("not GitHub")
        };
        let PackageId::GitHub(several) = name("github:a/b#c")? else {
            bail!("not GitHub")
        };
        assert_eq!((one.package(), several.package()), ("b", "c"));
        Ok(())
    }
}
