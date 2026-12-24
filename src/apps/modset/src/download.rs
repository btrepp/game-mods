//! Downloads, kept by checksum so each archive is fetched once.

use crate::digest::{self, Digest};
use crate::dirs;
use crate::link::Link;
use anyhow::{Context, Result, bail};
use std::fmt::Display;
use std::io::Read;
use std::path::PathBuf;

const MAX_ARCHIVE: u64 = 4 << 30;

pub fn get(url: &Link, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let from: Box<dyn Read> = match url.as_str().strip_prefix("file://") {
        Some(path) => {
            // On Windows it's file:///C:/…
            let path = if cfg!(windows) {
                path.trim_start_matches('/')
            } else {
                path
            };
            Box::new(std::fs::File::open(path).with_context(|| url.to_string())?)
        }
        None => Box::new(
            ureq::get(url.as_str())
                .set("User-Agent", "modset")
                .call()?
                .into_reader(),
        ),
    };
    from.take(max)
        .read_to_end(&mut bytes)
        .with_context(|| format!("downloading {url}"))?;
    Ok(bytes)
}

/// Whatever is there now.
pub fn newest(url: &Link) -> Result<Vec<u8>> {
    say!("  downloading {url}");
    let bytes = get(url, MAX_ARCHIVE)?;
    store(&bytes)?;
    Ok(bytes)
}

/// The archive with this checksum, from the cache or `url`.
pub fn archive(url: &Link, sha256: &Digest) -> Result<Vec<u8>> {
    keep(sha256, url, || {
        say!("  downloading {url}");
        get(url, MAX_ARCHIVE)
    })
}

/// What has this checksum, from the cache or else from `place`.
pub fn keep(
    sha256: &Digest,
    place: &impl Display,
    get: impl Fn() -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    if let Ok(bytes) = std::fs::read(cached(sha256)?)
        && digest::of(&bytes) == *sha256
    {
        return Ok(bytes);
    }
    let bytes = get()?;
    let got = digest::of(&bytes);
    if got != *sha256 {
        bail!("{place} has changed: its checksum should be {sha256}, but it's {got}");
    }
    store(&bytes)?;
    Ok(bytes)
}

pub fn store(bytes: &[u8]) -> Result<()> {
    std::fs::create_dir_all(dirs::cache()?)?;
    let cached = cached(&digest::of(bytes))?;
    std::fs::write(&cached, bytes).with_context(|| format!("writing {}", cached.display()))
}

fn cached(sha256: &Digest) -> Result<PathBuf> {
    Ok(dirs::cache()?.join(sha256.to_string()))
}
