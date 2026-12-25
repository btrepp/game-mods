//! The format: <https://github.com/blakesmith/rombp/blob/master/docs/bps_spec.md>

use crate::number::{Reader, SHORT, TOO_BIG, moved, number, reader, skip};
use anyhow::{Context, Result, bail};
use modset_tool::{Files, Input};

const START: [u8; 4] = *b"BPS1";
/// At the end, checksums of the file, of the result and of the patch before this one.
const SUMS: u64 = 12;

pub fn apply(files: &mut impl Files) -> Result<()> {
    let size = files.size(Input::Request);
    let end = size
        .checked_sub(SUMS)
        .filter(|end| *end >= 4)
        .context(SHORT)?;
    if word(files, 0) != u32::from_le_bytes(START) {
        bail!("it isn't a BPS patch");
    }
    let [file_sum, made_sum, patch_sum] = [0, 4, 8].map(|n| word(files, end.saturating_add(n)));
    if patch_sum != files.crc32(Input::Request, 0, end.saturating_add(8)) {
        bail!("the patch is damaged");
    }
    let patch = &mut reader(4, end);
    let file_size = number(files, patch)?;
    if file_size != files.size(Input::File) || file_sum != files.crc32(Input::File, 0, file_size) {
        bail!("the patch is for another version of that file");
    }
    let made_size = number(files, patch)?;
    let about = number(files, patch)?;
    skip(patch, about)?;
    put_together(files, patch, made_size)?;
    if made_sum != files.crc32(Input::Made, 0, made_size) {
        bail!("the result isn't what the patch says it should be");
    }
    Ok(())
}

fn word(files: &impl Files, at: u64) -> u32 {
    let mut bytes = [0; 4];
    files.read(Input::Request, at, &mut bytes);
    u32::from_le_bytes(bytes)
}

fn put_together(files: &mut impl Files, patch: &mut Reader, size: u64) -> Result<()> {
    let (mut made, mut in_file, mut in_made) = (0_u64, 0_u64, 0_u64);
    while patch.at < patch.end {
        let next = number(files, patch)?;
        let len = (next >> 2).saturating_add(1);
        let after = made.checked_add(len).filter(|after| *after <= size);
        let after = after.context("the patch makes more than it says")?;
        let past = |at: u64| at.checked_add(len).context(TOO_BIG);
        match next & 3 {
            0 => files.copy(Input::File, made, len),
            1 => {
                let at = skip(patch, len)?;
                files.copy(Input::Request, at, len);
            }
            2 => {
                let at = moved(files, patch, in_file)?;
                files.copy(Input::File, at, len);
                in_file = past(at)?;
            }
            _ => {
                let at = moved(files, patch, in_made)?;
                files.copy(Input::Made, at, len);
                in_made = past(at)?;
            }
        }
        made = after;
    }
    if made != size {
        bail!("the patch makes less than it says");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use modset_tool::memory;

    const FROM: &[u8] = b"hello world";
    const TO: &[u8] = b"hello, world world!!!!";

    fn sum(bytes: &[u8]) -> u32 {
        let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        memory(bytes, b"").crc32(Input::File, 0, len)
    }

    fn apply_to(patch: &[u8], file: &[u8]) -> Result<Vec<u8>> {
        let mut files = memory(file, patch);
        apply(&mut files)?;
        Ok(files.made)
    }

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
        for of in [FROM, TO] {
            patch.extend(sum(of).to_le_bytes());
        }
        let last = sum(&patch);
        patch.extend(last.to_le_bytes());
        patch
    }

    #[test]
    fn makes_the_new_file() -> Result<()> {
        assert_eq!(apply_to(&patch(), FROM)?, TO);
        Ok(())
    }

    #[test]
    fn refuses_the_wrong_file_or_a_bad_patch() {
        assert!(apply_to(&patch(), b"hello there").is_err());
        assert!(apply_to(b"BPS1", FROM).is_err());
        let good = patch();
        for at in 0..good.len() {
            let mut bad = good.clone();
            if let Some(byte) = bad.get_mut(at) {
                *byte ^= 1;
            }
            assert!(apply_to(&bad, FROM).is_err(), "byte {at}");
        }
    }

    #[test]
    fn reads_numbers() -> Result<()> {
        let read = |patch: &[u8]| {
            let files = memory(b"", patch);
            number(&files, &mut reader(0, files.size(Input::Request)))
        };
        assert_eq!(read(&[0x00, 0x80])?, 128);
        assert_eq!(read(&[0x7f, 0x81])?, 383);
        assert!(read(&[0; 12]).is_err());
        assert!(read(&[0; 2]).is_err());
        Ok(())
    }
}
