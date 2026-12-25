//! Reads what Unreal writes: numbers with the lowest byte first, and text with its length.

use anyhow::{Context, Result, bail};

pub struct Reader<'a> {
    left: &'a [u8],
}

pub fn reader(bytes: &[u8]) -> Reader<'_> {
    Reader { left: bytes }
}

pub fn bytes<'a>(from: &mut Reader<'a>, len: usize) -> Result<&'a [u8]> {
    let split = from.left.split_at_checked(len);
    let (bytes, left) = split.context("the pak's index is cut short")?;
    from.left = left;
    Ok(bytes)
}

/// All that's left.
pub fn rest<'a>(from: &mut Reader<'a>) -> &'a [u8] {
    std::mem::take(&mut from.left)
}

pub fn array<const N: usize>(from: &mut Reader) -> Result<[u8; N]> {
    Ok(bytes(from, N)?.try_into()?)
}

pub fn number(from: &mut Reader) -> Result<i32> {
    Ok(i32::from_le_bytes(array(from)?))
}

pub fn count(from: &mut Reader) -> Result<usize> {
    usize::try_from(number(from)?).context("the pak's index is damaged")
}

pub fn long(from: &mut Reader) -> Result<u64> {
    Ok(u64::from_le_bytes(array(from)?))
}

pub fn flag(from: &mut Reader) -> Result<bool> {
    match number(from)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => bail!("the pak's index is damaged"),
    }
}

/// Some text, as it is in the pak and to read. It ends with a zero, which is part of its length. A length
/// below zero is for UTF-16.
pub fn text<'a>(from: &mut Reader<'a>) -> Result<(&'a [u8], String)> {
    let start = from.left;
    let len = number(from)?;
    let size = usize::try_from(len.unsigned_abs())?;
    let text = if len < 0 {
        let size = size.checked_mul(2).context("the pak's index is damaged")?;
        let units = bytes(from, size)?.as_chunks::<2>().0;
        let units = units.iter().map(|unit| u16::from_le_bytes(*unit));
        String::from_utf16(&units.collect::<Vec<u16>>())?
    } else {
        bytes(from, size)?.iter().copied().map(char::from).collect()
    };
    let used = start.len().saturating_sub(from.left.len());
    let raw = start.get(..used).unwrap_or_default();
    Ok((raw, text.trim_end_matches('\0').to_owned()))
}
