//! Git's objects: files, folders and commits.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha1::{Digest as _, Sha1};
use std::fmt;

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

/// From how git writes it in folders and packs.
pub fn from_bytes(id: &[u8]) -> Result<ObjectId> {
    let id: String = id.iter().map(|b| format!("{b:02x}")).collect();
    id.try_into()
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

/// The commit it was made from. For a merge, that's the one the others went into.
pub fn parent(commit: &[u8]) -> Result<Option<ObjectId>> {
    let mut lines = commit
        .split(|b| *b == b'\n')
        .take_while(|line| !line.is_empty());
    let parent = lines.find_map(|line| line.strip_prefix(b"parent "));
    let id = |id| ObjectId::try_from(std::str::from_utf8(id)?.to_owned());
    parent.map(id).transpose()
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
        let id = from_bytes(id.get(1..).unwrap_or_default())?;
        entries.push((name.to_owned(), Entry { mode, id }));
        rest = after;
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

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
