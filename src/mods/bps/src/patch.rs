//! The format: <https://github.com/blakesmith/rombp/blob/master/docs/bps_spec.md>

use crate::number::{Reader, SHORT, TOO_BIG, moved, number, reader, skip};
use anyhow::{Context, Result, bail};
use modset_tool::{Files, Input, input};

const START: [u8; 4] = *b"BPS1";
/// At the end, checksums of the file, of the result and of the patch before this one.
const SUMS: u64 = 12;

pub fn apply(files: &mut impl Files) -> Result<()> {
    let (file, made) = (input(files, "file")?, input(files, "made")?);
    let patch = input(files, "with.patch")?;
    let size = files.size(patch);
    let end = size
        .checked_sub(SUMS)
        .filter(|end| *end >= 4)
        .context(SHORT)?;
    let word = |at| word(files, patch, at);
    if word(0) != u32::from_le_bytes(START) {
        bail!("it isn't a BPS patch");
    }
    let [file_sum, made_sum, patch_sum] = [0, 4, 8].map(|n| word(end.saturating_add(n)));
    if patch_sum != files.crc32(patch, 0, end.saturating_add(8)) {
        bail!("the patch is damaged");
    }
    let numbers = &mut reader(patch, 4, end);
    let file_size = number(files, numbers)?;
    if file_size != files.size(file) || file_sum != files.crc32(file, 0, file_size) {
        bail!("the patch is for another version of that file");
    }
    let made_size = number(files, numbers)?;
    let about = number(files, numbers)?;
    skip(numbers, about)?;
    put_together(files, [file, patch, made], numbers, made_size)?;
    if made_sum != files.crc32(made, 0, made_size) {
        bail!("the result isn't what the patch says it should be");
    }
    Ok(())
}

fn word(files: &impl Files, patch: Input, at: u64) -> u32 {
    let mut bytes = [0; 4];
    files.read(patch, at, &mut bytes);
    u32::from_le_bytes(bytes)
}

fn put_together(
    files: &mut impl Files,
    [file, patch, made]: [Input; 3],
    numbers: &mut Reader,
    size: u64,
) -> Result<()> {
    let (mut done, mut in_file, mut in_made) = (0_u64, 0_u64, 0_u64);
    while numbers.at < numbers.end {
        let next = number(files, numbers)?;
        let len = (next >> 2).saturating_add(1);
        let after = done.checked_add(len).filter(|after| *after <= size);
        let after = after.context("the patch makes more than it says")?;
        let past = |at: u64| at.checked_add(len).context(TOO_BIG);
        match next & 3 {
            0 => files.copy(file, done, len),
            1 => {
                let at = skip(numbers, len)?;
                files.copy(patch, at, len);
            }
            2 => {
                let at = moved(files, numbers, in_file)?;
                files.copy(file, at, len);
                in_file = past(at)?;
            }
            _ => {
                let at = moved(files, numbers, in_made)?;
                files.copy(made, at, len);
                in_made = past(at)?;
            }
        }
        done = after;
    }
    if done != size {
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
        let files = memory(&[("file", bytes)]);
        let file = files.find("file");
        file.map(|file| files.crc32(file, 0, len))
            .unwrap_or_default()
    }

    fn apply_to(patch: &[u8], file: &[u8]) -> Result<Vec<u8>> {
        let mut files = memory(&[("file", file), ("with.patch", patch)]);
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
            let files = memory(&[("with.patch", patch)]);
            let patch = input(&files, "with.patch")?;
            number(&files, &mut reader(patch, 0, files.size(patch)))
        };
        assert_eq!(read(&[0x00, 0x80])?, 128);
        assert_eq!(read(&[0x7f, 0x81])?, 383);
        assert!(read(&[0; 12]).is_err());
        assert!(read(&[0; 2]).is_err());
        Ok(())
    }
}
