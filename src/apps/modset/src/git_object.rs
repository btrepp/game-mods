//! Git's objects (files, folders and commits), and the packs that servers send them in.

use anyhow::{Context, Result, bail};
use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize};
use sha1::{Digest as _, Sha1};
use std::fmt;
use std::io::Read;

/// For one file, or a folder's list.
const MAX_SIZE: u64 = 64 << 20;

/// An object's name, which is a checksum of it.
///
/// Invariant: 40 lowercase hex digits.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ObjectId(String);

impl TryFrom<String> for ObjectId {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        if text.len() == 40 && text.bytes().all(hex) {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't a git object's SHA-1")
        }
    }
}

impl From<ObjectId> for String {
    fn from(id: ObjectId) -> Self {
        id.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Commit,
    Tree,
    Blob,
}

/// The object with this name in a pack. It's checked, so it doesn't matter who sent it.
pub fn in_pack(pack: &[u8], id: &ObjectId) -> Result<(Kind, Vec<u8>)> {
    let (header, mut rest) = pack.split_at_checked(12).context("it's cut short")?;
    if !header.starts_with(b"PACK") {
        bail!("it isn't a git pack");
    }
    // Each is asked for by itself, so it's the first. Anything else in there is of no use.
    let kind = match object_type(&mut rest)? {
        1 => Kind::Commit,
        2 => Kind::Tree,
        3 => Kind::Blob,
        other => bail!("the server sent {id} in a way modset can't read (type {other})"),
    };
    let mut bytes = Vec::new();
    ZlibDecoder::new(rest)
        .take(MAX_SIZE.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len())? > MAX_SIZE {
        bail!("it's over 64 MB, which is too big for modset to read from git");
    }
    let got = name(kind, &bytes)?;
    if got != *id {
        bail!("asked for {id}, but the server sent {got}");
    }
    Ok((kind, bytes))
}

/// The type is in the first byte, which more of the size follows. That's only a hint for us.
fn object_type(rest: &mut &[u8]) -> Result<u8> {
    let mut next = || -> Result<u8> {
        let (byte, after) = rest.split_first().context("it's cut short")?;
        *rest = after;
        Ok(*byte)
    };
    let first = next()?;
    let mut byte = first;
    while byte & 0x80 != 0 {
        byte = next()?;
    }
    Ok((first >> 4) & 7)
}

pub fn name(kind: Kind, bytes: &[u8]) -> Result<ObjectId> {
    let kind = match kind {
        Kind::Commit => "commit",
        Kind::Tree => "tree",
        Kind::Blob => "blob",
    };
    let mut sha = Sha1::new();
    sha.update(format!("{kind} {}\0", bytes.len()));
    sha.update(bytes);
    format!("{:x}", sha.finalize()).try_into()
}

/// The folder at the top, in a commit.
pub fn tree(commit: &[u8]) -> Result<ObjectId> {
    let line = commit.split(|b| *b == b'\n').next().unwrap_or_default();
    let id = std::str::from_utf8(line)?.strip_prefix("tree ");
    id.context("the commit has no tree")?.to_owned().try_into()
}

/// When a commit was made, in seconds since 1970.
pub fn time(commit: &[u8]) -> Result<u64> {
    let mut lines = commit
        .split(|b| *b == b'\n')
        .take_while(|line| !line.is_empty());
    let line = lines.find_map(|line| line.strip_prefix(b"committer "));
    let line = line.context("the commit has no committer")?;
    // `Name <mail> seconds zone`, and the name doesn't have to be UTF-8.
    let mut from_end = line.rsplit(|b| *b == b' ').skip(1);
    let seconds = from_end.next().context("the commit has no time")?;
    Ok(std::str::from_utf8(seconds)?.parse()?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    File,
    Program,
    Folder,
    /// A link or a submodule.
    Other,
}

/// Something in a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub mode: Mode,
    pub id: ObjectId,
}

/// What's in a folder, by name.
pub fn entries(tree: &[u8]) -> Result<Vec<(String, Entry)>> {
    let (mut entries, mut rest) = (Vec::new(), tree);
    // Each is `mode name`, a zero byte, and the 20 bytes of its id.
    while let Some(end) = rest.iter().position(|b| *b == 0) {
        let (head, after) = rest.split_at_checked(end).context("it's cut short")?;
        let (id, after) = after.split_at_checked(21).context("it's cut short")?;
        let head = std::str::from_utf8(head).context("a file name isn't text")?;
        let (mode, name) = head.split_once(' ').context("it isn't a folder")?;
        let mode = match mode {
            "100644" | "100664" => Mode::File,
            "100755" => Mode::Program,
            "40000" => Mode::Folder,
            _ => Mode::Other,
        };
        let id: String = id.iter().skip(1).map(|b| format!("{b:02x}")).collect();
        let id = id.try_into()?;
        entries.push((name.to_owned(), Entry { mode, id }));
        rest = after;
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    fn pack(kind: u8, bytes: &[u8]) -> Result<Vec<u8>> {
        let mut pack = b"PACK\0\0\0\x02\0\0\0\x01".to_vec();
        pack.extend([0x80 | (kind << 4), 0x01]); // two bytes of size, which isn't used
        let mut zlib = ZlibEncoder::new(pack, Compression::default());
        zlib.write_all(bytes)?;
        Ok(zlib.finish()?)
    }

    #[test]
    fn reads_and_checks_an_object() -> Result<()> {
        // What `git hash-object` says for `hello\n`.
        let id = ObjectId::try_from("ce013625030ba8dba906f756967f9e9ca394464a".to_owned())?;
        assert_eq!(
            in_pack(&pack(3, b"hello\n")?, &id)?,
            (Kind::Blob, b"hello\n".to_vec())
        );
        assert!(in_pack(&pack(3, b"other\n")?, &id).is_err());
        assert!(in_pack(&pack(6, b"hello\n")?, &id).is_err(), "a delta");
        assert!(in_pack(b"PACK", &id).is_err());
        Ok(())
    }

    #[test]
    fn finds_its_way() -> Result<()> {
        let mut folder = b"100644 a.toml\0".to_vec();
        folder.extend([1; 20]);
        folder.extend(b"40000 mods\0");
        folder.extend([0xab; 20]);
        let found = entries(&folder)?;
        let found = found
            .iter()
            .map(|(n, e)| (n.as_str(), e.mode, e.id.to_string()));
        let toml = ("a.toml", Mode::File, "01".repeat(20));
        assert!(found.eq([toml, ("mods", Mode::Folder, "ab".repeat(20))]));
        assert!(entries(b"100644 a\0short").is_err());
        let id = "0".repeat(40);
        let commit = format!("tree {id}\nparent x\n");
        assert_eq!(tree(commit.as_bytes())?.to_string(), id);
        Ok(())
    }
}
