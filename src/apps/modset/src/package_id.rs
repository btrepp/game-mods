//! A package's name, which is just where it comes from. There's no central list.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum PackageId {
    GitHub(Repo),
    /// An `https://` or `file://` link to a zip.
    Link(String),
}

/// `owner/repo`, or `owner/repo/package` for one of several: the newest release with a file
/// called `<repo>.zip` or `<package>.zip`.
///
/// Invariant: every part is a plain name, and the owner and repo are lowercase, since
/// GitHub ignores their case.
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

    pub fn file_name(&self) -> String {
        format!("{}.zip", self.package.as_ref().unwrap_or(&self.repo))
    }
}

impl TryFrom<String> for PackageId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text.starts_with("https://") || text.starts_with("file:///") {
            return Ok(Self::Link(text));
        }
        let parts: Vec<&str> = text.split('/').collect();
        let (owner, repo, package) = match parts.as_slice() {
            [owner, repo] => (owner, repo, None),
            [owner, repo, package] => (owner, repo, Some(package)),
            _ => bail!("{text:?} isn't owner/repo, owner/repo/package or an https:// link"),
        };
        if !parts.iter().all(|part| is_part(part)) {
            bail!("{text:?} has a part that isn't a plain name");
        }
        Ok(Self::GitHub(Repo {
            owner: owner.to_lowercase(),
            repo: repo.to_lowercase(),
            package: package.map(|p| (*p).to_owned()),
        }))
    }
}

impl From<PackageId> for String {
    fn from(id: PackageId) -> Self {
        id.to_string()
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Link(url) => f.write_str(url),
            Self::GitHub(Repo {
                owner,
                repo,
                package: None,
            }) => write!(f, "{owner}/{repo}"),
            Self::GitHub(Repo {
                owner,
                repo,
                package: Some(package),
            }) => write!(f, "{owner}/{repo}/{package}"),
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
            name("BTrepp/Game-Mods/Song")?.to_string(),
            "btrepp/game-mods/Song"
        );
        assert_eq!(
            name("https://example.com/a.zip")?.to_string(),
            "https://example.com/a.zip"
        );
        for bad in [
            "name",
            "a/b/c/d",
            "../x",
            "a/..",
            "/x",
            "x/",
            "http://example.com/a.zip",
            "a b/c",
        ] {
            assert!(name(bad).is_err(), "{bad}");
        }
        let PackageId::GitHub(one) = name("a/b")? else {
            bail!("not GitHub")
        };
        let PackageId::GitHub(several) = name("a/b/c")? else {
            bail!("not GitHub")
        };
        assert_eq!(
            (one.file_name(), several.file_name()),
            ("b.zip".to_owned(), "c.zip".to_owned())
        );
        Ok(())
    }
}
