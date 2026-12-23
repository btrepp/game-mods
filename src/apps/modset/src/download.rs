//! Downloads, kept by checksum so each archive is fetched once.

use crate::digest::{self, Digest};
use crate::dirs;
use anyhow::{Context, Result, bail};
use std::io::Read as _;

const MAX_ARCHIVE: u64 = 4 << 30;

pub fn get(url: &str, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let reply = ureq::get(url).set("User-Agent", "modset").call()?;
    reply
        .into_reader()
        .take(max)
        .read_to_end(&mut bytes)
        .with_context(|| format!("downloading {url}"))?;
    Ok(bytes)
}

/// The archive with this checksum, from the cache or `url`.
pub fn archive(url: &str, sha256: &Digest) -> Result<Vec<u8>> {
    let dir = dirs::cache()?;
    let cached = dir.join(format!("{sha256}.zip"));
    if let Ok(bytes) = std::fs::read(&cached)
        && digest::of(&bytes) == *sha256
    {
        return Ok(bytes);
    }
    say!("  downloading {url}");
    let bytes = get(url, MAX_ARCHIVE)?;
    let got = digest::of(&bytes);
    if got != *sha256 {
        bail!("{url} has changed: its checksum is {got}, the index says {sha256}");
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(&cached, &bytes).with_context(|| format!("writing {}", cached.display()))?;
    Ok(bytes)
}
