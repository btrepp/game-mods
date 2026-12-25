//! Reads a patch from start to end, in the numbers it's written in.

use anyhow::{Context, Result};
use modset_tool::{Files, Input};

pub const SHORT: &str = "the patch is cut short";
pub const TOO_BIG: &str = "a number in the patch is too big";
/// Read at once, as each time is a call to modset.
const BUFFER: usize = 4096;

pub struct Reader {
    patch: Input,
    pub at: u64,
    /// Where its checksums start.
    pub end: u64,
    /// The part from `from` on.
    buffer: [u8; BUFFER],
    from: u64,
    len: usize,
}

pub fn reader(patch: Input, at: u64, end: u64) -> Reader {
    Reader {
        patch,
        at,
        end,
        buffer: [0; BUFFER],
        from: 0,
        len: 0,
    }
}

/// Leaves out what isn't numbers. Returns where that was.
pub fn skip(reader: &mut Reader, len: u64) -> Result<u64> {
    let was = reader.at;
    let to = was.checked_add(len).filter(|to| *to <= reader.end);
    reader.at = to.context(SHORT)?;
    Ok(was)
}

fn byte(files: &impl Files, reader: &mut Reader) -> Result<u8> {
    let at = skip(reader, 1)?;
    if let Some(byte) = buffered(reader, at) {
        return Ok(byte);
    }
    let left = usize::try_from(reader.end.saturating_sub(at)).unwrap_or(BUFFER);
    reader.len = left.min(BUFFER);
    reader.from = at;
    let part = reader.buffer.get_mut(..reader.len).context(SHORT)?;
    files.read(reader.patch, at, part);
    buffered(reader, at).context(SHORT)
}

fn buffered(reader: &Reader, at: u64) -> Option<u8> {
    let into = usize::try_from(at.checked_sub(reader.from)?).ok()?;
    reader.buffer.get(..reader.len)?.get(into).copied()
}

/// Seven bits at a time, lowest first. The last has its top bit set. Each one after the first also adds one,
/// so that there's only one way to write a number.
pub fn number(files: &impl Files, reader: &mut Reader) -> Result<u64> {
    let (mut all, mut unit) = (0_u64, 1_u64);
    loop {
        let byte = byte(files, reader)?;
        let more = u64::from(byte & 0x7f).checked_mul(unit);
        all = more
            .and_then(|more| all.checked_add(more))
            .context(TOO_BIG)?;
        if byte & 0x80 != 0 {
            return Ok(all);
        }
        unit = unit.checked_mul(128).context(TOO_BIG)?;
        all = all.checked_add(unit).context(TOO_BIG)?;
    }
}

/// `at`, moved by the next number. Its lowest bit says which way.
pub fn moved(files: &impl Files, reader: &mut Reader, at: u64) -> Result<u64> {
    let by = number(files, reader)?;
    let to = match by & 1 {
        0 => at.checked_add(by >> 1),
        _ => at.checked_sub(by >> 1),
    };
    to.context(TOO_BIG)
}
