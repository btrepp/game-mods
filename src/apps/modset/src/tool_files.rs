//! What a tool works on: files it can read, and the one it makes. The tool says what goes where and modset
//! does the copying, so a big file costs a tool nothing.

use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

/// What's been made so far, which can be read like the others.
pub const MADE: u32 = u32::MAX;

/// Copied at once, at most.
const CHUNK: u64 = if cfg!(test) { 16 } else { 1 << 20 };

struct Sized {
    file: File,
    size: u64,
}

pub struct ToolFiles {
    inputs: Vec<Sized>,
    made: Sized,
    /// How big it can get.
    most: u64,
}

/// `made` is an empty file.
pub fn open(inputs: Vec<File>, made: File, most: u64) -> Result<ToolFiles> {
    let sized = |file: File| -> Result<Sized> {
        let size = file.metadata()?.len();
        Ok(Sized { file, size })
    };
    Ok(ToolFiles {
        inputs: inputs.into_iter().map(sized).collect::<Result<_>>()?,
        made: Sized {
            file: made,
            size: 0,
        },
        most,
    })
}

/// The file that was made.
pub fn made(files: ToolFiles) -> File {
    files.made.file
}

pub fn size(files: &ToolFiles, input: u32) -> Result<u64> {
    Ok(find(files, input)?.size)
}

fn find(files: &ToolFiles, input: u32) -> Result<&Sized> {
    if input == MADE {
        return Ok(&files.made);
    }
    let input = usize::try_from(input)?;
    files.inputs.get(input).context("there's no such input")
}

/// The file, ready to be read from there.
fn piece(files: &ToolFiles, input: u32, at: u64, len: u64) -> Result<&File> {
    let Sized { file, size } = find(files, input)?;
    if at.checked_add(len).is_none_or(|end| end > *size) {
        bail!("it asked for something past the end of a file");
    }
    let mut from = file;
    from.seek(SeekFrom::Start(at))?;
    Ok(file)
}

pub fn read(files: &ToolFiles, input: u32, at: u64, to: &mut [u8]) -> Result<()> {
    let mut from = piece(files, input, at, u64::try_from(to.len())?)?;
    Ok(from.read_exact(to)?)
}

pub fn crc32(files: &ToolFiles, input: u32, at: u64, len: u64) -> Result<u32> {
    let mut left = piece(files, input, at, len)?.take(len);
    let mut hash = crc32fast::Hasher::new();
    let mut buffer = vec![0; usize::try_from(len.min(CHUNK))?];
    while left.limit() > 0 {
        let count = left.read(&mut buffer)?;
        let some = buffer.get(..count).filter(|some| !some.is_empty());
        hash.update(some.context("a file got shorter")?);
    }
    Ok(hash.finalize())
}

/// Adds something of the tool's own to the result.
pub fn write(files: &mut ToolFiles, bytes: &[u8]) -> Result<()> {
    let end = room(files, u64::try_from(bytes.len())?)?;
    append(&files.made, bytes)?;
    files.made.size = end;
    Ok(())
}

/// Adds a piece of a file to the result. One of what's been made can run into itself, which repeats it.
pub fn copy(files: &mut ToolFiles, input: u32, at: u64, len: u64) -> Result<()> {
    let end = room(files, len)?;
    if input == MADE {
        repeat(&files.made, at, len)?;
    } else {
        let from = piece(files, input, at, len)?;
        let mut to = &files.made.file;
        to.seek(SeekFrom::End(0))?;
        // The system does the copying, and some disks only have to note that it's the same.
        if std::io::copy(&mut from.take(len), &mut to)? != len {
            bail!("a file got shorter");
        }
    }
    files.made.size = end;
    Ok(())
}

/// How big the result is with that much more.
fn room(files: &ToolFiles, more: u64) -> Result<u64> {
    let end = files.made.size.checked_add(more);
    end.filter(|end| *end <= files.most)
        .context("it makes too much")
}

fn append(made: &Sized, bytes: &[u8]) -> Result<()> {
    let mut to = &made.file;
    to.seek(SeekFrom::End(0))?;
    Ok(to.write_all(bytes)?)
}

fn repeat(made: &Sized, at: u64, len: u64) -> Result<()> {
    if len == 0 {
        return Ok(());
    }
    // It's the same again after this many.
    let period = made.size.checked_sub(at).filter(|period| *period > 0);
    let period = period.context("it asked for something past the end of a file")?;
    let mut from = &made.file;
    let mut piece = vec![0; usize::try_from(period.min(len).min(CHUNK))?];
    let fits = period <= CHUNK;
    if fits {
        from.seek(SeekFrom::Start(at))?;
        from.read_exact(&mut piece)?;
        // Several at once, as a short one would take many writes.
        let times = usize::try_from(len.min(CHUNK))?.checked_div(piece.len());
        piece = piece.repeat(times.unwrap_or(1).max(1));
    }
    let mut done = 0;
    while done < len {
        let left = usize::try_from(len.saturating_sub(done).min(CHUNK))?;
        let count = left.min(piece.len());
        let some = piece.get_mut(..count).context("it's no longer")?;
        if !fits {
            from.seek(SeekFrom::Start(at.saturating_add(done)))?;
            from.read_exact(some)?;
        }
        append(made, some)?;
        done = done.saturating_add(u64::try_from(count)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(inputs: &[&[u8]], most: u64) -> Result<ToolFiles> {
        let file = |bytes: &&[u8]| -> Result<File> {
            let mut file = tempfile::tempfile()?;
            file.write_all(bytes)?;
            Ok(file)
        };
        let inputs = inputs.iter().map(file).collect::<Result<_>>()?;
        open(inputs, tempfile::tempfile()?, most)
    }

    fn all(files: &ToolFiles) -> Result<Vec<u8>> {
        let mut bytes = vec![0; usize::try_from(size(files, MADE)?)?];
        read(files, MADE, 0, &mut bytes)?;
        Ok(bytes)
    }

    #[test]
    fn puts_pieces_together() -> Result<()> {
        let mut files = files(&[b"0123456789", b"abc"], 100)?;
        copy(&mut files, 0, 8, 2)?;
        write(&mut files, b"-")?;
        copy(&mut files, 1, 0, 3)?;
        copy(&mut files, 0, 0, 1)?;
        assert_eq!(all(&files)?, b"89-abc0");
        assert_eq!(size(&files, 0)?, 10);
        assert_eq!(crc32(&files, MADE, 3, 3)?, crc32fast::hash(b"abc"));
        let mut two = [0; 2];
        read(&files, 1, 1, &mut two)?;
        assert_eq!(&two, b"bc");
        Ok(())
    }

    /// Every way that a piece, its repeats and the chunks can line up.
    #[test]
    fn repeats_what_it_made() -> Result<()> {
        let start: Vec<u8> = (0..40).collect();
        for at in 0..40_usize {
            for len in 0..60_usize {
                let mut files = files(&[&start], 100)?;
                copy(&mut files, 0, 0, 40)?;
                copy(&mut files, MADE, u64::try_from(at)?, u64::try_from(len)?)?;
                let again = start.iter().skip(at).cycle().take(len);
                let right: Vec<u8> = start.iter().chain(again).copied().collect();
                assert_eq!(all(&files)?, right, "{len} from {at}");
            }
        }
        Ok(())
    }

    #[test]
    fn stays_in_the_files() -> Result<()> {
        let mut files = files(&[b"0123456789"], 12)?;
        assert!(copy(&mut files, MADE, 0, 1).is_err(), "nothing's made yet");
        assert!(copy(&mut files, 0, 9, 2).is_err());
        assert!(copy(&mut files, 0, u64::MAX, 2).is_err());
        assert!(copy(&mut files, 1, 0, 1).is_err(), "no such input");
        assert!(crc32(&files, 0, 0, 11).is_err());
        assert!(read(&files, 0, 10, &mut [0]).is_err());
        copy(&mut files, 0, 0, 10)?;
        assert!(copy(&mut files, MADE, 10, 1).is_err());
        assert!(write(&mut files, b"abc").is_err(), "too much");
        assert_eq!(all(&files)?, b"0123456789");
        Ok(())
    }
}
