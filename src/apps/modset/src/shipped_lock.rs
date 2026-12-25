//! The `modset.lock` that a mod has next to its `modset.toml`: the versions it was made with.

use crate::link::Link;
use crate::lock::{Lock, Locked};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};

pub const NAME: &str = "modset.lock";

pub fn read(bytes: &[u8]) -> Result<Vec<Locked>> {
    let lock: Lock = toml::from_str(std::str::from_utf8(bytes)?)?;
    for locked in &lock.packages {
        check(locked).with_context(|| locked.name.to_string())?;
    }
    Ok(lock.packages)
}

/// Someone else wrote it, so it has to be what its name says, and not from another place under that name.
fn check(locked: &Locked) -> Result<()> {
    if let Some(from) = &locked.from {
        bail!("it's from {from}, by an override, and those only work in the player's own set");
    }
    let url = &locked.url;
    let is_there = match (&locked.name, &locked.release, &locked.commit) {
        (PackageId::GitHub(repo), Some(release), None) => {
            let place = format!(
                "https://github.com/{}/releases/download/{release}/",
                repo.path()
            );
            starts_with(url, &place)
        }
        (PackageId::Git(folder), None, Some(_)) => url == folder.repo(),
        (PackageId::Link(link), None, None) => url == link,
        _ => false,
    };
    if !is_there {
        bail!("{url} isn't where that is");
    }
    Ok(())
}

/// GitHub ignores capitals.
fn starts_with(url: &Link, place: &str) -> bool {
    let start = url.as_str().get(..place.len());
    start.is_some_and(|start| start.eq_ignore_ascii_case(place))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_from_where_the_name_says() {
        let is_good = |text: &str| {
            let text = format!("[[package]]\n{text}\nsha256 = '{}'", "0".repeat(64));
            read(text.as_bytes()).is_ok()
        };
        let commit = "a".repeat(40);
        let at = "https://github.com/T/a/releases/download/v1/a.zip";
        for good in [
            format!("name = 'github:t/a'\nrelease = 'v1'\nurl = '{at}'"),
            format!("name = 'git+https://a.b/c#d'\ncommit = '{commit}'\nurl = 'https://a.b/c'"),
            "name = 'https://a.b/c.zip'\nurl = 'https://a.b/c.zip'".to_owned(),
        ] {
            assert!(is_good(&good), "{good}");
        }
        for bad in [
            format!("name = 'github:t/b'\nrelease = 'v1'\nurl = '{at}'"),
            format!("name = 'github:t/a'\nrelease = 'v2'\nurl = '{at}'"),
            format!("name = 'github:t/a'\nurl = '{at}'"),
            format!("name = 'git+https://a.b/c#d'\ncommit = '{commit}'\nurl = 'https://a.b/x'"),
            "name = 'https://a.b/c.zip'\nurl = 'https://a.b/x.zip'".to_owned(),
            "name = 'https://a.b/c.zip'\nfrom = 'github:t/a'\nurl = 'https://a.b/c.zip'".to_owned(),
        ] {
            assert!(!is_good(&bad), "{bad}");
        }
    }
}
