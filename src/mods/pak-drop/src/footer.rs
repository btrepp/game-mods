//! The end of a pak, which says where its index is.

use crate::reader::{array, long, number, reader};
use anyhow::{Context, Result, bail};
use modset_tool::{Files, Input};

const MAGIC: i32 = 0x5A6F_12E1;
const VERSION: i32 = 11;
/// A key's ID and whether the index is encrypted, then the magic number, the version, where the index is
/// and its size and checksum, then five names of compression methods.
const SIZE: usize = 16 + 1 + 4 + 4 + 8 + 8 + 20 + 5 * 32;

pub struct Footer {
    pub key: [u8; 16],
    pub compression: [u8; 5 * 32],
    /// Where the index is. It's the last thing before this.
    pub index: u64,
    pub size: u64,
    pub sha1: [u8; 20],
}

pub fn read(files: &impl Files, pak: Input) -> Result<Footer> {
    let size = u64::try_from(SIZE)?;
    let at = files.size(pak).checked_sub(size);
    let at = at.context("it isn't a pak")?;
    let mut bytes = [0; SIZE];
    files.read(pak, at, &mut bytes);
    let from = &mut reader(&bytes);
    let (key, encrypted) = (array(from)?, array::<1>(from)? != [0]);
    let (magic, version) = (number(from)?, number(from)?);
    if magic != MAGIC {
        bail!("it isn't a pak, or one of an old version");
    }
    if version != VERSION {
        bail!("it's a pak of version {version}, and this only knows version {VERSION}");
    }
    if encrypted {
        bail!("the pak's index is encrypted");
    }
    let footer = Footer {
        index: long(from)?,
        size: long(from)?,
        sha1: array(from)?,
        key,
        compression: array(from)?,
    };
    if footer
        .index
        .checked_add(footer.size)
        .is_none_or(|end| end > at)
    {
        bail!("the pak is damaged");
    }
    Ok(footer)
}

pub fn write(footer: &Footer) -> Vec<u8> {
    [
        footer.key.as_slice(),
        &[0],
        &MAGIC.to_le_bytes(),
        &VERSION.to_le_bytes(),
        &footer.index.to_le_bytes(),
        &footer.size.to_le_bytes(),
        &footer.sha1,
        &footer.compression,
    ]
    .concat()
}
