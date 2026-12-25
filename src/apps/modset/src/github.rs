//! Finds a package's newest release on GitHub.

use crate::download;
use crate::link::Link;
use crate::package_id::Repo;
use crate::unpack;
use crate::version::Tag;
use anyhow::{Context, Result, bail};
use serde::Deserialize;

const PER_PAGE: usize = 100;
/// GitHub lists at most 1000 releases.
const MAX_PAGES: usize = 10;
const MAX_REPLY: u64 = 64 << 20;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    /// Like `2026-12-23T08:34:10Z`, so the newest is last in text order.
    published_at: Option<String>,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: Link,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub release: String,
    pub url: Link,
}

pub fn newest(repo: &Repo) -> Result<Found> {
    let mut all: Vec<Release> = Vec::new();
    for page in 1..=MAX_PAGES {
        let url = format!("{}?per_page={PER_PAGE}&page={page}", repo.releases_url()).try_into()?;
        let reply = download::get(&url, MAX_REPLY).with_context(|| {
            format!(
                "asking GitHub for the releases of {}: is it there, and public?",
                repo.path()
            )
        })?;
        let releases: Vec<Release> =
            serde_json::from_slice(&reply).context("GitHub's list of releases")?;
        let last = releases.len() < PER_PAGE;
        all.extend(releases);
        if last {
            break;
        }
    }
    pick(all, repo.package())
}

/// The release with that tag, whatever kind it is.
pub fn at(repo: &Repo, tag: &Tag) -> Result<Found> {
    let url = format!("{}/tags/{tag}", repo.releases_url()).try_into()?;
    let reply = download::get(&url, MAX_REPLY).with_context(|| {
        format!(
            "asking GitHub for release {tag} of {}: is it there?",
            repo.path()
        )
    })?;
    let release: Release = serde_json::from_slice(&reply).context("GitHub's release")?;
    let files = files(repo.package());
    match file(release.assets, &files) {
        Some(url) => Ok(Found {
            release: release.tag_name,
            url,
        }),
        None => bail!("release {tag} has none of {}", files.join(", ")),
    }
}

fn files(package: &str) -> [String; unpack::ENDINGS.len()] {
    unpack::ENDINGS.map(|ending| format!("{package}.{ending}"))
}

fn file(assets: Vec<Asset>, files: &[String]) -> Option<Link> {
    let mut assets = assets.into_iter();
    let asset = assets.find(|a| files.contains(&a.name.to_lowercase()))?;
    Some(asset.browser_download_url)
}

/// By date, since GitHub doesn't list them in order.
fn pick(releases: Vec<Release>, package: &str) -> Result<Found> {
    let files = files(package);
    let published = releases.into_iter().filter(|r| !r.draft && !r.prerelease);
    let with_file = published.filter_map(|r| {
        let url = file(r.assets, &files)?;
        Some((
            r.published_at?,
            Found {
                release: r.tag_name,
                url,
            },
        ))
    });
    match with_file.max_by(|(a, _), (b, _)| a.cmp(b)) {
        Some((_, found)) => Ok(found),
        None => bail!("no release has any of {}", files.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_release_with_the_file() -> Result<()> {
        let release = |tag: &str, date: &str, pre: bool, file: &str| {
            format!(
                r#"{{"tag_name":"{tag}","published_at":"{date}","draft":false,"prerelease":{pre},
                    "assets":[{{"name":"{file}","browser_download_url":"https://x/{tag}"}}]}}"#
            )
        };
        let list = [
            release("other-1", "2026-12-25T00:00:00Z", false, "other-song.zip"),
            release("song-1", "2026-12-21T00:00:00Z", false, "song.zip"),
            release("song-3", "2026-12-23T00:00:00Z", false, "Song.zip"),
            release("song-2", "2026-12-22T00:00:00Z", false, "song.zip"),
            release("song-4", "2026-12-24T00:00:00Z", true, "song.zip"),
        ];
        let parse = || serde_json::from_str::<Vec<Release>>(&format!("[{}]", list.join(",")));
        assert_eq!(pick(parse()?, "song")?.release, "song-3");
        assert!(pick(parse()?, "missing").is_err());
        Ok(())
    }
}
