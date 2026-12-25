//! Downloads, kept by checksum so each archive is fetched once.

use crate::digest::{self, Digest};
use crate::dirs;
use crate::link::Link;
use crate::manual;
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

/// What has this checksum: from the cache, the player's own downloads, or else from `place`.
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
    if let Some(file) = manual::file(sha256)? {
        let bytes = std::fs::read(&file).with_context(|| file.display().to_string())?;
        if digest::of(&bytes) == *sha256 {
            return Ok(bytes);
        }
    }
    let bytes = get()?;
    let got = digest::of(&bytes);
    if got != *sha256 {
        if is_web_page(&bytes) {
            bail!(
                "{place} is a web page, not a file; if a person has to download it there, its package needs source.interactive = true"
            );
        }
        bail!("{place} has changed: its checksum should be {sha256}, but it's {got}");
    }
    store(&bytes)?;
    Ok(bytes)
}

/// What sites give in place of a file, to log in for one.
fn is_web_page(bytes: &[u8]) -> bool {
    let start = bytes.get(..bytes.len().min(512)).unwrap_or_default();
    let start = String::from_utf8_lossy(start).to_lowercase();
    let start = start.trim_start_matches('\u{feff}').trim_start();
    start.starts_with("<!doctype html") || start.starts_with("<html")
}

/// Whether `keep` has it without getting it.
pub fn have(sha256: &Digest) -> Result<bool> {
    Ok(cached(sha256)?.is_file() || manual::file(sha256)?.is_some())
}

pub fn store(bytes: &[u8]) -> Result<()> {
    std::fs::create_dir_all(dirs::cache()?)?;
    let cached = cached(&digest::of(bytes))?;
    std::fs::write(&cached, bytes).with_context(|| format!("writing {}", cached.display()))
}

fn cached(sha256: &Digest) -> Result<PathBuf> {
    Ok(dirs::cache()?.join(sha256.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_web_page() {
        assert!(is_web_page(b"\n<!DOCTYPE html>\n<html>"));
        assert!(is_web_page(b"<html lang='en'>"));
        assert!(!is_web_page(b"PK\x03\x04 <html>"));
        assert!(!is_web_page(b""));
    }
}
