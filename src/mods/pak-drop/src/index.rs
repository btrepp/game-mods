//! A pak's index: the main part, then the files by a hash of their path, then by their names. The main part
//! has where the other two are, and an entry for each file with where its data is.

use crate::names::{self, Folder};
use crate::reader::{Reader, array, count, flag, long, reader, rest, text};
use anyhow::{Context, Result, bail};
use sha1::{Digest, Sha1};

/// The index and all that comes after it, up to the end of the pak.
pub struct Index<'a> {
    /// The folder that its files go in, as it is in the pak.
    mount: &'a [u8],
    count: usize,
    /// What the paths' hashes start with.
    seed: [u8; 8],
    hashes: Option<Hashes<'a>>,
    pub folders: Vec<Folder<'a>>,
    /// The entries. The ones of dropped files stay, so that the others stay where they are.
    entries: &'a [u8],
}

struct Hashes<'a> {
    /// The hash of a path, and which entry it is.
    all: Vec<([u8; 8], i32)>,
    /// Those names that the game keeps, if it doesn't keep them all.
    folders: Vec<Folder<'a>>,
}

pub fn sha1(bytes: &[u8]) -> [u8; 20] {
    Sha1::digest(bytes).into()
}

/// `tail` starts with the main part, which is `size` long and `at` there in the pak.
pub fn read(tail: &[u8], at: u64, size: u64) -> Result<Index<'_>> {
    let main = &mut reader(
        tail.get(..usize::try_from(size)?)
            .context("it's cut short")?,
    );
    let (mount, folder) = text(main)?;
    let (count, seed) = (count(main)?, array(main)?);
    let hashes = part(main, tail, at)?;
    let names = part(main, tail, at)?.context("the pak doesn't have the names of its files")?;
    let hashes = hashes.map(|hashes| self::hashes(&mut reader(hashes), &folder));
    Ok(Index {
        mount,
        count,
        seed,
        hashes: hashes.transpose()?,
        folders: names::read(&mut reader(names), &folder)?,
        entries: rest(main),
    })
}

/// Another part of the index, if it has that.
fn part<'a>(main: &mut Reader, tail: &'a [u8], at: u64) -> Result<Option<&'a [u8]>> {
    if !flag(main)? {
        return Ok(None);
    }
    let (start, size, sum) = (long(main)?, long(main)?, array(main)?);
    let start = usize::try_from(
        start
            .checked_sub(at)
            .context("the pak's index is in pieces")?,
    )?;
    let end = start.checked_add(usize::try_from(size)?);
    let part = end.and_then(|end| tail.get(start..end));
    let part = part.context("the pak's index is cut short")?;
    if sha1(part) != sum {
        bail!("the pak's index is damaged");
    }
    Ok(Some(part))
}

fn hashes<'a>(from: &mut Reader<'a>, mount: &str) -> Result<Hashes<'a>> {
    let mut all = Vec::new();
    for _ in 0..count(from)? {
        let hash = array(from)?;
        all.push((hash, i32::from_le_bytes(array(from)?)));
    }
    Ok(Hashes {
        all,
        folders: names::read(from, mount)?,
    })
}

/// Without these entries, to go `at` there in the pak. Also gives how long the main part is.
pub fn write(index: &Index, dropped: &[i32], at: u64) -> Result<(Vec<u8>, usize)> {
    let hashes = index.hashes.as_ref().map(|hashes| -> Result<_> {
        let kept = hashes.all.iter().filter(|(_, e)| !dropped.contains(e));
        let kept: Vec<_> = kept.collect();
        let mut part = i32::try_from(kept.len())?.to_le_bytes().to_vec();
        for (hash, entry) in kept {
            part.extend(hash);
            part.extend(entry.to_le_bytes());
        }
        part.extend(names::write(&hashes.folders, dropped)?);
        Ok(part)
    });
    let hashes = hashes.transpose()?;
    let names = names::write(&index.folders, dropped)?;
    // It's as long wherever the other parts are.
    let size = main(index, dropped, hashes.as_deref(), &names, 0)?.len();
    let after = at.checked_add(u64::try_from(size)?);
    let after = after.context("the pak is too big")?;
    let main = main(index, dropped, hashes.as_deref(), &names, after)?;
    Ok(([main, hashes.unwrap_or_default(), names].concat(), size))
}

/// The main part, if the others start at `after`.
fn main(
    index: &Index,
    dropped: &[i32],
    hashes: Option<&[u8]>,
    names: &[u8],
    after: u64,
) -> Result<Vec<u8>> {
    let count = index.count.checked_sub(dropped.len());
    let count = i32::try_from(count.context("the pak's index is damaged")?)?;
    let names_at = after.checked_add(u64::try_from(hashes.map_or(0, <[u8]>::len))?);
    let place = |part: Option<&[u8]>, at: u64| -> Result<Vec<u8>> {
        let Some(part) = part else {
            return Ok(0_i32.to_le_bytes().to_vec());
        };
        let size = u64::try_from(part.len())?.to_le_bytes();
        Ok([
            &1_i32.to_le_bytes(),
            at.to_le_bytes().as_slice(),
            &size,
            &sha1(part),
        ]
        .concat())
    };
    Ok([
        index.mount,
        &count.to_le_bytes(),
        &index.seed,
        &place(hashes, after)?,
        &place(Some(names), names_at.context("the pak is too big")?)?,
        index.entries,
    ]
    .concat())
}

/// Only for `bytes` that are a part by themselves.
#[cfg(test)]
pub fn made_of<'a>(
    mount: &'a [u8],
    names: &'a [u8],
    hashes: &'a [u8],
    entries: &'a [u8],
) -> Result<Index<'a>> {
    let folder = text(&mut reader(mount))?.1;
    let folders = names::read(&mut reader(names), &folder)?;
    Ok(Index {
        mount,
        count: names::files(&folders).count(),
        seed: [7; 8],
        hashes: Some(self::hashes(&mut reader(hashes), &folder)?),
        folders,
        entries,
    })
}
