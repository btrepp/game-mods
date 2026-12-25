//! What's in a file. Big ones stay where they are until they're written, as mods can be bigger than
//! the memory a game leaves.

use crate::digest::{self, Digest};
use crate::unpack::{self, Archive};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{Read as _, Seek as _, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Anything smaller is simply read. Tests have a low one, to be quick.
pub const BIG: u64 = if cfg!(test) { 1 << 10 } else { 16 << 20 };

#[derive(Clone, Debug)]
pub enum Content {
    Here(Vec<u8>),
    File(PathBuf),
    /// One without a name, which is gone when nothing uses it any more.
    Temporary(Arc<File>),
    Packed(Packed),
}

/// A file that's still in its archive.
#[derive(Clone, Debug)]
pub struct Packed {
    pub archive: Archive,
    pub name: String,
    pub size: u64,
    pub sha256: Digest,
}

pub fn of_file(path: &Path) -> std::io::Result<Content> {
    let mut file = File::open(path)?;
    let about = file.metadata()?;
    if about.is_file() && about.len() > BIG {
        return Ok(Content::File(path.to_owned()));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Content::Here(bytes))
}

pub fn of_temporary(mut file: File) -> Result<Content> {
    if file.metadata()?.len() > BIG {
        return Ok(Content::Temporary(Arc::new(file)));
    }
    let mut bytes = Vec::new();
    file.rewind()?;
    file.read_to_end(&mut bytes)?;
    Ok(Content::Here(bytes))
}

/// As a file, which is a temporary one in that folder if it isn't one yet.
pub fn open(content: &Content, temporary: &Path) -> Result<File> {
    if let Content::File(path) = content {
        return File::open(path).with_context(|| path.display().to_string());
    }
    let mut file = tempfile::tempfile_in(temporary)?;
    write(content, &mut file)?;
    Ok(file)
}

pub fn digest(content: &Content) -> Result<Digest> {
    match content {
        Content::Here(bytes) => Ok(digest::of(bytes)),
        Content::File(path) => digest::of_file(path).with_context(|| path.display().to_string()),
        Content::Temporary(file) => Ok(digest::copy(&mut start(file)?, &mut std::io::sink())?),
        Content::Packed(packed) => Ok(packed.sha256.clone()),
    }
}

pub fn into_bytes(content: Content) -> Result<Vec<u8>> {
    if let Content::Here(bytes) = content {
        return Ok(bytes);
    }
    let mut bytes = Vec::new();
    write(&content, &mut bytes)?;
    Ok(bytes)
}

pub fn write(content: &Content, to: &mut dyn Write) -> Result<()> {
    match content {
        Content::Here(bytes) => to.write_all(bytes)?,
        Content::File(path) => {
            std::io::copy(&mut File::open(path)?, to)
                .with_context(|| path.display().to_string())?;
        }
        Content::Temporary(file) => {
            std::io::copy(&mut start(file)?, to)?;
        }
        Content::Packed(packed) => {
            if unpack::copy(&packed.archive, &packed.name, to)? != packed.sha256 {
                bail!("{} didn't unpack the same way twice", packed.name);
            }
        }
    }
    Ok(())
}

fn start(mut file: &File) -> std::io::Result<&File> {
    file.rewind()?;
    Ok(file)
}

pub fn is_same(a: &Content, b: &Content) -> Result<bool> {
    Ok(size(a)? == size(b)? && digest(a)? == digest(b)?)
}

pub fn size(content: &Content) -> Result<u64> {
    Ok(match content {
        Content::Here(bytes) => u64::try_from(bytes.len())?,
        Content::File(path) => path.metadata()?.len(),
        Content::Temporary(file) => file.metadata()?.len(),
        Content::Packed(packed) => packed.size,
    })
}
