//! Reads files out of the kinds of archive that mods come in.

use crate::content::{self, Content, Packed};
use crate::digest::{self, Digest};
use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use sevenz_rust2::{ArchiveReader, Password};
use std::io::{Cursor, Read, Write};
use std::rc::Rc;

/// For messages.
pub const KINDS: &str = "zip, 7z or tar.gz";
/// What their names end in.
pub const ENDINGS: [&str; 3] = ["zip", "7z", "tar.gz"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Zip,
    SevenZip,
    TarGz,
}

/// Shared by the files that are still in it.
pub type Archive = Rc<Vec<u8>>;

/// One file in an archive.
pub struct Unpacked {
    pub name: String,
    pub content: Content,
    pub executable: bool,
}

/// What an archive says about a file in it.
struct Entry {
    name: String,
    size: u64,
    executable: bool,
    is_link: bool,
}

type Visit<'a> = &'a mut dyn FnMut(Entry, &mut dyn Read) -> Result<()>;

/// By how it starts, since links needn't end in a file name.
pub fn kind(bytes: &[u8]) -> Option<Kind> {
    let starts: [(&[u8], Kind); 3] = [
        (b"PK", Kind::Zip),
        (b"7z\xbc\xaf\x27\x1c", Kind::SevenZip),
        (b"\x1f\x8b", Kind::TarGz),
    ];
    let mut known = starts.into_iter();
    known
        .find(|(start, _)| bytes.starts_with(start))
        .map(|(_, kind)| kind)
}

/// The files that `wanted` says yes to, given their names.
pub fn files(
    archive: &Archive,
    wanted: &mut dyn FnMut(&str) -> Result<bool>,
) -> Result<Vec<Unpacked>> {
    let mut files = Vec::new();
    each(archive, &mut |entry, from| {
        let Entry { name, size, .. } = entry;
        if !wanted(&name)? {
            return Ok(());
        }
        if entry.is_link {
            bail!("{name} is a link to another file, which modset can't install");
        }
        let content = if size > content::BIG {
            Content::Packed(Packed {
                archive: archive.clone(),
                name: name.clone(),
                size,
                sha256: digest::copy(from, &mut std::io::sink())?,
            })
        } else {
            let mut bytes = Vec::new();
            from.read_to_end(&mut bytes)?;
            Content::Here(bytes)
        };
        files.push(Unpacked {
            name,
            content,
            executable: entry.executable,
        });
        Ok(())
    })?;
    Ok(files)
}

/// Unpacks only that one. Returns the checksum of what it wrote.
pub fn copy(archive: &[u8], name: &str, to: &mut dyn Write) -> Result<Digest> {
    let mut copied = None;
    each(archive, &mut |entry, from| {
        if entry.name == name && copied.is_none() {
            copied = Some(digest::copy(from, to)?);
        }
        Ok(())
    })?;
    copied.with_context(|| format!("{name} isn't in the archive"))
}

fn each(archive: &[u8], visit: Visit) -> Result<()> {
    match kind(archive) {
        Some(Kind::Zip) => zip(archive, visit).context("reading the zip"),
        Some(Kind::SevenZip) => seven_zip(archive, visit).context("reading the 7z"),
        Some(Kind::TarGz) => tar_gz(archive, visit).context("reading the tar.gz"),
        None => bail!("not a {KINDS} file"),
    }
}

fn zip(archive: &[u8], visit: Visit) -> Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive))?;
    for i in 0..zip.len() {
        let mut file = zip.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let entry = Entry {
            name: file.name()?.into_owned(),
            size: file.size(),
            executable: file.unix_mode().is_some_and(is_executable),
            is_link: false,
        };
        visit(entry, &mut file)?;
    }
    Ok(())
}

fn seven_zip(archive: &[u8], visit: Visit) -> Result<()> {
    let mut reader = ArchiveReader::new(Cursor::new(archive), Password::empty())?;
    // The callback can't return our errors, so they wait here.
    let mut failed = Ok(());
    reader.for_each_entries(|file, contents| {
        if failed.is_err() || file.is_directory() || file.is_anti_item() {
            return Ok(true);
        }
        let entry = Entry {
            name: file.name().to_owned(),
            size: file.size(),
            executable: unix_mode(file.windows_attributes()).is_some_and(is_executable),
            is_link: false,
        };
        failed = visit(entry, contents);
        Ok(true)
    })?;
    failed
}

/// 7-Zip on Linux keeps the mode in the high half, and sets this bit to say so.
fn unix_mode(attributes: u32) -> Option<u32> {
    (attributes & 0x8000 != 0).then_some(attributes >> 16)
}

fn tar_gz(archive: &[u8], visit: Visit) -> Result<()> {
    let mut tar = tar::Archive::new(GzDecoder::new(archive));
    for file in tar.entries()? {
        let mut file = file?;
        let kind = file.header().entry_type();
        let is_link = kind.is_symlink() || kind.is_hard_link();
        if !(kind.is_file() || is_link) {
            continue;
        }
        let name = String::from_utf8(file.path_bytes().into_owned())?;
        let entry = Entry {
            name: name.strip_prefix("./").unwrap_or(&name).to_owned(),
            size: file.size(),
            executable: is_executable(file.header().mode()?),
            is_link,
        };
        visit(entry, &mut file)?;
    }
    Ok(())
}

fn is_executable(mode: u32) -> bool {
    mode & 0o100 != 0
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter};

    const RUN: (&str, &[u8]) = ("mod/run.sh", b"#!/bin/sh");
    const TEXT: (&str, &[u8]) = ("mod/modset.toml", b"description = 'x'\nplatform.any = {}");

    fn tar_gz(files: [(&str, &[u8]); 2]) -> Result<Vec<u8>> {
        let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        for ((name, bytes), mode) in files.into_iter().zip([0o755, 0o644]) {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len().try_into()?);
            header.set_mode(mode);
            tar.append_data(&mut header, format!("./{name}"), bytes)?;
        }
        Ok(tar.into_inner()?.finish()?)
    }

    fn seven_zip(files: [(&str, &[u8]); 2]) -> Result<Vec<u8>> {
        let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()))?;
        for ((name, bytes), mode) in files.into_iter().zip([0o755, 0o644]) {
            let mut entry = ArchiveEntry::new_file(name);
            entry.has_windows_attributes = true;
            entry.windows_attributes = (mode << 16) | 0x8000;
            writer.push_archive_entry(entry, Some(bytes))?;
        }
        Ok(writer.finish()?.into_inner())
    }

    fn zip(files: [(&str, &[u8]); 2]) -> Result<Vec<u8>> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for ((name, bytes), mode) in files.into_iter().zip([0o755, 0o644]) {
            let options = zip::write::SimpleFileOptions::default()
                .system(zip::System::Unix)
                .unix_permissions(mode);
            writer.start_file(name, options)?;
            writer.write_all(bytes)?;
        }
        Ok(writer.finish()?.into_inner())
    }

    /// The same two files in each kind.
    pub fn one_of_each() -> Result<[Archive; 3]> {
        each_with([RUN, TEXT])
    }

    fn each_with(files: [(&str, &[u8]); 2]) -> Result<[Archive; 3]> {
        Ok([zip(files)?, seven_zip(files)?, tar_gz(files)?].map(Rc::new))
    }

    #[test]
    fn every_kind_reads_the_same() -> Result<()> {
        for archive in one_of_each()? {
            let all = files(&archive, &mut |_| Ok(true))?;
            let mut seen = Vec::new();
            for file in all {
                let bytes = content::into_bytes(file.content)?;
                seen.push((file.name, bytes, file.executable));
            }
            let is = |(name, bytes): (&str, &[u8]), executable| {
                (name.to_owned(), bytes.to_vec(), executable)
            };
            assert_eq!(
                seen,
                [is(RUN, true), is(TEXT, false)],
                "{:?}",
                kind(&archive)
            );
            let some = files(&archive, &mut |name| Ok(name == TEXT.0))?;
            assert_eq!(some.len(), 1);
            assert!(files(&archive, &mut |_| bail!("no")).is_err());
        }
        assert!(files(&Rc::new(b"Rar!".to_vec()), &mut |_| Ok(true)).is_err());
        Ok(())
    }

    #[test]
    fn big_files_stay_packed() -> Result<()> {
        let size = usize::try_from(content::BIG)?.saturating_add(1);
        let big: Vec<u8> = (0_u8..=250).cycle().take(size).collect();
        for archive in each_with([("big", &big), TEXT])? {
            let all = files(&archive, &mut |_| Ok(true))?;
            let packed = all.iter().map(|f| matches!(f.content, Content::Packed(_)));
            assert_eq!(packed.collect::<Vec<_>>(), [true, false]);
            let content = all.into_iter().next().context("a file")?.content;
            assert_eq!(content::digest(&content)?, digest::of(&big));
            assert!(content::into_bytes(content)? == big);
        }
        Ok(())
    }
}
