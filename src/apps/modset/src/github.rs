//! Finds modset's newest release on GitHub.

use crate::download;
use crate::link::Link;
use crate::moment::Moment;
use crate::package_id::is_part;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::fmt;

const PER_PAGE: usize = 100;
/// GitHub lists at most 1000 releases.
const MAX_PAGES: usize = 10;
const MAX_REPLY: u64 = 64 << 20;

#[derive(Deserialize)]
struct Release {
    published_at: Option<Moment>,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: Link,
}

/// Invariant: both are plain names.
#[derive(Debug)]
pub struct Repo {
    owner: String,
    name: String,
}

impl TryFrom<&str> for Repo {
    type Error = anyhow::Error;
    fn try_from(text: &str) -> Result<Self> {
        match text.split_once('/') {
            Some((owner, name)) if is_part(owner) && is_part(name) => Ok(Self {
                owner: owner.to_owned(),
                name: name.to_owned(),
            }),
            Some(_) | None => bail!("it should be github:owner/repo"),
        }
    }
}

impl fmt::Display for Repo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// The link to that file in the newest release that has it.
pub fn newest(repo: &Repo, file: &str) -> Result<Link> {
    let releases = format!("https://api.github.com/repos/{repo}/releases");
    let mut all: Vec<Release> = Vec::new();
    for page in 1..=MAX_PAGES {
        let url = format!("{releases}?per_page={PER_PAGE}&page={page}").try_into()?;
        let reply = download::get(&url, MAX_REPLY).with_context(|| {
            format!("asking GitHub for the releases of {repo}: is it there, and public?")
        })?;
        let releases: Vec<Release> =
            serde_json::from_slice(&reply).context("GitHub's list of releases")?;
        let last = releases.len() < PER_PAGE;
        all.extend(releases);
        if last {
            break;
        }
    }
    pick(all, file)
}

/// By date, since GitHub doesn't list them in order.
fn pick(releases: Vec<Release>, file: &str) -> Result<Link> {
    let published = releases.into_iter().filter(|r| !r.draft && !r.prerelease);
    let with_file = published.filter_map(|r| {
        let asset = r.assets.into_iter().find(|asset| asset.name == file)?;
        Some((r.published_at?, asset.browser_download_url))
    });
    match with_file.max_by(|(a, _), (b, _)| a.cmp(b)) {
        Some((_, url)) => Ok(url),
        None => bail!("no release has {file}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_release_with_the_file() -> Result<()> {
        let release = |tag: &str, date: &str, pre: bool, file: &str| {
            format!(
                r#"{{"published_at":"{date}","draft":false,"prerelease":{pre},
                    "assets":[{{"name":"{file}","browser_download_url":"https://x/{tag}"}}]}}"#
            )
        };
        let list = [
            release("other-1", "2026-12-25T00:00:00Z", false, "other-song.zip"),
            release("song-1", "2026-12-21T00:00:00Z", false, "song.zip"),
            release("song-3", "2026-12-23T00:00:00Z", false, "song.zip"),
            release("song-2", "2026-12-22T00:00:00Z", false, "song.zip"),
            release("song-4", "2026-12-24T00:00:00Z", true, "song.zip"),
        ];
        let parse = || serde_json::from_str::<Vec<Release>>(&format!("[{}]", list.join(",")));
        assert_eq!(pick(parse()?, "song.zip")?.as_str(), "https://x/song-3");
        assert!(pick(parse()?, "missing.zip").is_err());
        Ok(())
    }

    #[test]
    fn a_repo_is_two_plain_names() {
        assert!(Repo::try_from("me/mods").is_ok());
        for bad in ["me", "me/mods#other", "me/../x", "/mods"] {
            assert!(Repo::try_from(bad).is_err(), "{bad}");
        }
    }
}
