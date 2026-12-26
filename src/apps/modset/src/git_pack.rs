//! The packs that git's servers send objects in: <https://git-scm.com/docs/pack-format>.

use crate::git_object::{self, Kind, ObjectId};
use anyhow::{Context, Result, bail};
use flate2::bufread::ZlibDecoder;
use std::io::Read;

/// For all that's in one.
const MAX_SIZE: u64 = 64 << 20;

pub struct Object {
    pub id: ObjectId,
    pub kind: Kind,
    pub bytes: Vec<u8>,
}

/// How many there are, which comes first.
pub fn count(pack: &[u8]) -> Result<u32> {
    let (header, _) = pack.split_first_chunk::<12>().context("it's cut short")?;
    let count = header.last_chunk::<4>().context("it's cut short")?;
    if !header.starts_with(b"PACK") {
        bail!("it isn't a git pack");
    }
    Ok(u32::from_be_bytes(*count))
}

/// Each is named after what's in it, so it doesn't matter who sent them.
pub fn objects(pack: &[u8]) -> Result<Vec<Object>> {
    let mut left = MAX_SIZE;
    let mut objects = Vec::new();
    let count = count(pack)?;
    let (_, mut rest) = pack.split_at_checked(12).context("it's cut short")?;
    for _ in 0..count {
        let object = next(&mut rest, &objects, left)?;
        let size = u64::try_from(object.bytes.len())?;
        left = left.checked_sub(size).context("it's too big")?;
        objects.push(object);
    }
    Ok(objects)
}

fn next(rest: &mut &[u8], before: &[Object], max: u64) -> Result<Object> {
    let (kind, bytes) = match object_type(rest)? {
        1 => (Kind::Commit, unpack(rest, max)?),
        2 => (Kind::Tree, unpack(rest, max)?),
        3 => (Kind::Blob, unpack(rest, max)?),
        // Changes to another one. We never say that we can read those that count back to it.
        7 => {
            let (base, after) = rest.split_at_checked(20).context("it's cut short")?;
            *rest = after;
            let base = git_object::from_bytes(base)?;
            let base = before.iter().find(|object| object.id == base);
            let base = base.context("it's made from something that isn't there")?;
            let changes = unpack(rest, max)?;
            (base.kind, changed(&base.bytes, &changes, max)?)
        }
        other => bail!("there's something in it that modset can't read (type {other})"),
    };
    let id = git_object::name(kind, &bytes)?;
    Ok(Object { id, kind, bytes })
}

/// It's in the first byte, which more of the size follows. That's only a hint for us.
fn object_type(rest: &mut &[u8]) -> Result<u8> {
    let first = byte(rest)?;
    let mut next = first;
    while next & 0x80 != 0 {
        next = byte(rest)?;
    }
    Ok((first >> 4) & 7)
}

/// Takes no more than its own part.
fn unpack(rest: &mut &[u8], max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    ZlibDecoder::new(rest)
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len())? > max {
        bail!("it's over 64 MB, which is too big for modset to read from git");
    }
    Ok(bytes)
}

/// Puts one together from parts of another and what's new.
fn changed(base: &[u8], mut changes: &[u8], max: u64) -> Result<Vec<u8>> {
    let rest = &mut changes;
    for _ in 0..2 {
        while byte(rest)? & 0x80 != 0 {} // the sizes of both
    }
    let mut bytes = Vec::new();
    while !rest.is_empty() {
        let what = byte(rest)?;
        let part = if what & 0x80 == 0 {
            let (part, after) = rest
                .split_at_checked(what.into())
                .context("it's cut short")?;
            *rest = after;
            part
        } else {
            let start = number(rest, what, 0..4)?;
            let size = match number(rest, what, 4..7)? {
                0 => 0x1_0000,
                size => size,
            };
            let part = base.get(start..).and_then(|base| base.get(..size));
            part.context("it's made from more than there is")?
        };
        bytes.extend_from_slice(part);
        if u64::try_from(bytes.len())? > max {
            bail!("it's too big");
        }
    }
    Ok(bytes)
}

/// The smallest byte first. Only those that aren't zero are there, which `what` has a bit for each of.
fn number(rest: &mut &[u8], what: u8, bits: std::ops::Range<u8>) -> Result<usize> {
    let mut number = 0;
    for (place, bit) in bits.enumerate() {
        if what & (1 << bit) != 0 {
            number |= usize::from(byte(rest)?) << place.saturating_mul(8);
        }
    }
    Ok(number)
}

fn byte(rest: &mut &[u8]) -> Result<u8> {
    let (byte, after) = rest.split_first().context("it's cut short")?;
    *rest = after;
    Ok(*byte)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    fn packed(kind: u8, base: &[u8], bytes: &[u8]) -> Result<Vec<u8>> {
        let mut object = vec![0x80 | (kind << 4), 0x01]; // two bytes of size, which isn't used
        object.extend(base);
        let mut zlib = ZlibEncoder::new(object, Compression::default());
        zlib.write_all(bytes)?;
        Ok(zlib.finish()?)
    }

    fn pack(objects: &[Vec<u8>]) -> Result<Vec<u8>> {
        let mut pack = b"PACK\0\0\0\x02".to_vec();
        pack.extend(u32::try_from(objects.len())?.to_be_bytes());
        pack.extend(objects.concat());
        pack.extend([0; 20]); // a checksum, which isn't used
        Ok(pack)
    }

    #[test]
    fn reads_several_and_changes_to_them() -> Result<()> {
        // What `git hash-object` says for `hello\n`.
        let hello = "ce013625030ba8dba906f756967f9e9ca394464a";
        let id: Vec<u8> = (0..40)
            .step_by(2)
            .filter_map(|at| u8::from_str_radix(hello.get(at..)?.get(..2)?, 16).ok())
            .collect();
        // `hell` from the start, a new `!`, and the `\n` at 5.
        let changes = [6, 6, 0x90, 4, 1, b'!', 0x91, 5, 1];
        let both = [packed(3, &[], b"hello\n")?, packed(7, &id, &changes)?];
        let read = objects(&pack(&both)?)?;
        let bytes: Vec<&[u8]> = read.iter().map(|object| &*object.bytes).collect();
        assert_eq!(bytes, [&b"hello\n"[..], b"hell!\n"]);
        assert_eq!(read.first().map(|o| o.id.to_string()), Some(hello.into()));
        let [_, alone] = both;
        assert!(
            objects(&pack(&[alone])?).is_err(),
            "what it changes is gone"
        );
        assert!(objects(&pack(&[packed(6, &[], b"")?])?).is_err());
        assert_eq!(count(&pack(&[])?)?, 0);
        assert!(count(b"PACK").is_err());
        Ok(())
    }
}
