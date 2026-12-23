//! Downloads, kept by checksum so each archive is fetched once.

use crate::digest::{self, Digest};
use crate::dirs;
use anyhow::{Context, Result, bail};
use std::io::Read;
use std::path::PathBuf;

const MAX_ARCHIVE: u64 = 4 << 30;

/// `https://…`, or `file:///…` for a file on this computer.
pub fn get(url: &str, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let from: Box<dyn Read> = match url.strip_prefix("file://") {
        Some(path) => Box::new(std::fs::File::open(path).with_context(|| url.to_owned())?),
        None => Box::new(
            ureq::get(url)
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
pub fn newest(url: &str) -> Result<Vec<u8>> {
    say!("  downloading {url}");
    let bytes = get(url, MAX_ARCHIVE)?;
    std::fs::create_dir_all(dirs::cache()?)?;
    let cached = cached(&digest::of(&bytes))?;
    std::fs::write(&cached, &bytes).with_context(|| format!("writing {}", cached.display()))?;
    Ok(bytes)
}

/// The archive with this checksum, from the cache or `url`.
pub fn archive(url: &str, sha256: &Digest) -> Result<Vec<u8>> {
    if let Ok(bytes) = std::fs::read(cached(sha256)?)
        && digest::of(&bytes) == *sha256
    {
        return Ok(bytes);
    }
    let bytes = newest(url)?;
    let got = digest::of(&bytes);
    if got != *sha256 {
        bail!("{url} has changed: its checksum should be {sha256}, but it's {got}");
    }
    Ok(bytes)
}

fn cached(sha256: &Digest) -> Result<PathBuf> {
    Ok(dirs::cache()?.join(format!("{sha256}.zip")))
}
