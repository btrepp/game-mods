//! Applies BPS patches, which people make to change any kind of file without sharing the original.
//! Each has checksums of the file it's for and of the result.
//! The format: <https://github.com/blakesmith/rombp/blob/master/docs/bps_spec.md>

use anyhow::{Context, Result, bail};

const START: &[u8] = b"BPS1";
/// Checksums of the original, the result, and the patch up to there.
const END: usize = 12;
const MAX_SIZE: usize = 1 << 30;

pub fn apply(patch: &[u8], original: &[u8]) -> Result<Vec<u8>> {
    let end = patch.len().checked_sub(END).context("it's cut short")?;
    let (body, sums) = patch.split_at_checked(end).context("it's cut short")?;
    let mut rest = body.strip_prefix(START).context("it isn't a BPS patch")?;
    if checksum(patch, 8)? != crc32fast::hash(but_last(patch, 4)?) {
        bail!("the patch is damaged");
    }
    let from_size = number(&mut rest)?;
    if from_size != original.len() || checksum(sums, 0)? != crc32fast::hash(original) {
        bail!("it's for another version of that file");
    }
    let size = number(&mut rest)?;
    if size > MAX_SIZE {
        bail!("the result would be too big");
    }
    let about = number(&mut rest)?;
    take(&mut rest, about)?;
    let result = run(rest, original, size)?;
    if result.len() != size || checksum(sums, 4)? != crc32fast::hash(&result) {
        bail!("the result isn't what it should be");
    }
    Ok(result)
}

/// Builds the result from pieces of the original, of the patch, and of the result so far.
fn run(mut rest: &[u8], original: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut result = Vec::new();
    result.try_reserve_exact(size)?;
    let (mut from_original, mut from_result) = (0, 0);
    while !rest.is_empty() {
        let action = number(&mut rest)?;
        let length = (action >> 2).saturating_add(1);
        if length > size.saturating_sub(result.len()) {
            bail!("it makes more than it says");
        }
        match action & 3 {
            0 => result.extend_from_slice(piece(original, result.len(), length)?),
            1 => result.extend_from_slice(take(&mut rest, length)?),
            2 => {
                from_original = moved(from_original, number(&mut rest)?)?;
                result.extend_from_slice(piece(original, from_original, length)?);
                from_original = from_original.saturating_add(length);
            }
            _ => {
                from_result = moved(from_result, number(&mut rest)?)?;
                // It can run into what it's adding, which repeats it.
                for _ in 0..length {
                    result.push(*result.get(from_result).context("it's past the end")?);
                    from_result = from_result.saturating_add(1);
                }
            }
        }
    }
    Ok(result)
}

fn piece(bytes: &[u8], at: usize, length: usize) -> Result<&[u8]> {
    let end = at.checked_add(length);
    end.and_then(|end| bytes.get(at..end))
        .context("it's past the end")
}

fn take<'a>(rest: &mut &'a [u8], length: usize) -> Result<&'a [u8]> {
    let (taken, after) = rest.split_at_checked(length).context("it's cut short")?;
    *rest = after;
    Ok(taken)
}

/// The lowest bit says which way.
fn moved(at: usize, by: usize) -> Result<usize> {
    let to = if by & 1 == 1 {
        at.checked_sub(by >> 1)
    } else {
        at.checked_add(by >> 1)
    };
    to.context("it's past the end")
}

/// Seven bits at a time, lowest first. The last has its top bit set.
fn number(rest: &mut &[u8]) -> Result<usize> {
    let next = |all: usize, byte: u8, unit: usize| {
        all.checked_add(usize::from(byte & 0x7f).checked_mul(unit)?)
    };
    let (mut all, mut unit) = (0_usize, 1_usize);
    loop {
        let byte = take(rest, 1)?.first().copied().unwrap_or_default();
        all = next(all, byte, unit).context("a number is too big")?;
        if byte & 0x80 != 0 {
            return Ok(all);
        }
        unit = unit.checked_mul(128).context("a number is too big")?;
        all = all.checked_add(unit).context("a number is too big")?;
    }
}

/// The one that many bytes into the last twelve.
fn checksum(patch: &[u8], at: usize) -> Result<u32> {
    let sums = patch.len().checked_sub(END).context("it's cut short")?;
    let sum = piece(patch, sums.saturating_add(at), 4)?;
    Ok(u32::from_le_bytes(sum.try_into()?))
}

fn but_last(bytes: &[u8], count: usize) -> Result<&[u8]> {
    let end = bytes.len().checked_sub(count);
    end.and_then(|end| bytes.get(..end))
        .context("it's cut short")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: &[u8] = b"hello world";
    const TO: &[u8] = b"hello, world world!!!!";

    /// Uses each kind of piece.
    fn patch() -> Vec<u8> {
        let action = |kind: u8, length: u8| 0x80 | (length.wrapping_sub(1) << 2) | kind;
        let mut patch = START.to_vec();
        patch.extend([0x80 | 11, 0x80 | 22, 0x80]);
        patch.push(action(0, 5)); // hello
        patch.extend([action(1, 1), b',']);
        patch.extend([action(2, 6), 0x80 | (5 << 1)]); // " world"
        patch.extend([action(2, 6), 0x80 | (6 << 1) | 1]); // again, 6 back
        patch.extend([action(1, 1), b'!']);
        patch.extend([action(3, 3), 0x80 | (18 << 1)]); // more of that
        for sum in [crc32fast::hash(FROM), crc32fast::hash(TO)] {
            patch.extend(sum.to_le_bytes());
        }
        let sum = crc32fast::hash(&patch);
        patch.extend(sum.to_le_bytes());
        patch
    }

    #[test]
    fn makes_the_new_file() -> Result<()> {
        assert_eq!(apply(&patch(), FROM)?, TO);
        Ok(())
    }

    #[test]
    fn refuses_the_wrong_file_or_a_bad_patch() {
        assert!(apply(&patch(), b"hello there").is_err());
        assert!(apply(b"BPS1", FROM).is_err());
        let good = patch();
        for at in 0..good.len() {
            let mut bad = good.clone();
            if let Some(byte) = bad.get_mut(at) {
                *byte ^= 1;
            }
            assert!(apply(&bad, FROM).is_err(), "byte {at}");
        }
    }

    #[test]
    fn reads_numbers() -> Result<()> {
        assert_eq!(number(&mut &[0x00, 0x80][..])?, 128);
        assert_eq!(number(&mut &[0x7f, 0x81][..])?, 383);
        assert!(number(&mut &[0; 12][..]).is_err());
        Ok(())
    }
}
