//! Reads files out of the kinds of archive that mods come in.

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use sevenz_rust2::{ArchiveReader, Password};
use std::io::{Cursor, Read};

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

/// One file in an archive.
pub struct Unpacked {
    pub name: String,
    pub bytes: Vec<u8>,
    pub executable: bool,
}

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
    archive: &[u8],
    wanted: &mut dyn FnMut(&str) -> Result<bool>,
) -> Result<Vec<Unpacked>> {
    match kind(archive) {
        Some(Kind::Zip) => zip(archive, wanted).context("reading the zip"),
        Some(Kind::SevenZip) => seven_zip(archive, wanted).context("reading the 7z"),
        Some(Kind::TarGz) => tar_gz(archive, wanted).context("reading the tar.gz"),
        None => bail!("not a {KINDS} file"),
    }
}

fn zip(archive: &[u8], wanted: &mut dyn FnMut(&str) -> Result<bool>) -> Result<Vec<Unpacked>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive))?;
    let mut files = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name()?.into_owned();
        if entry.is_dir() || !wanted(&name)? {
            continue;
        }
        files.push(Unpacked {
            name,
            executable: entry.unix_mode().is_some_and(is_executable),
            bytes: read(&mut entry)?,
        });
    }
    Ok(files)
}

fn seven_zip(
    archive: &[u8],
    wanted: &mut dyn FnMut(&str) -> Result<bool>,
) -> Result<Vec<Unpacked>> {
    let mut reader = ArchiveReader::new(Cursor::new(archive), Password::empty())?;
    let mut files = Vec::new();
    // The callback can't return our errors, so they wait here.
    let mut failed = Ok(());
    reader.for_each_entries(|entry, contents| {
        if failed.is_err() || entry.is_directory() || entry.is_anti_item() {
            return Ok(true);
        }
        match wanted(entry.name()) {
            Ok(false) => {}
            Ok(true) => files.push(Unpacked {
                name: entry.name().to_owned(),
                executable: unix_mode(entry.windows_attributes()).is_some_and(is_executable),
                bytes: {
                    let mut bytes = Vec::new();
                    contents.read_to_end(&mut bytes)?;
                    bytes
                },
            }),
            Err(e) => failed = Err(e),
        }
        Ok(true)
    })?;
    failed.map(|()| files)
}

/// 7-Zip on Linux keeps the mode in the high half, and sets this bit to say so.
fn unix_mode(attributes: u32) -> Option<u32> {
    (attributes & 0x8000 != 0).then_some(attributes >> 16)
}

fn tar_gz(archive: &[u8], wanted: &mut dyn FnMut(&str) -> Result<bool>) -> Result<Vec<Unpacked>> {
    let mut tar = tar::Archive::new(GzDecoder::new(archive));
    let mut files = Vec::new();
    for entry in tar.entries()? {
        let mut entry = entry?;
        let kind = entry.header().entry_type();
        let link = kind.is_symlink() || kind.is_hard_link();
        if !(kind.is_file() || link) {
            continue;
        }
        let name = String::from_utf8(entry.path_bytes().into_owned())?;
        let name = name.strip_prefix("./").unwrap_or(&name).to_owned();
        if !wanted(&name)? {
            continue;
        }
        if link {
            bail!("{name} is a link to another file, which modset can't install");
        }
        files.push(Unpacked {
            name,
            executable: is_executable(entry.header().mode()?),
            bytes: read(&mut entry)?,
        });
    }
    Ok(files)
}

fn read(from: &mut dyn Read) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    from.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn is_executable(mode: u32) -> bool {
    mode & 0o100 != 0
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter};
    use std::io::Write as _;

    const RUN: (&str, &[u8]) = ("mod/run.sh", b"#!/bin/sh");
    const TEXT: (&str, &[u8]) = ("mod/modset.toml", b"description = 'x'\nplatform.any = {}");

    fn tar_gz() -> Result<Vec<u8>> {
        let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        for ((name, bytes), mode) in [(RUN, 0o755), (TEXT, 0o644)] {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len().try_into()?);
            header.set_mode(mode);
            tar.append_data(&mut header, format!("./{name}"), bytes)?;
        }
        Ok(tar.into_inner()?.finish()?)
    }

    fn seven_zip() -> Result<Vec<u8>> {
        let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()))?;
        for ((name, bytes), mode) in [(RUN, 0o755), (TEXT, 0o644)] {
            let mut entry = ArchiveEntry::new_file(name);
            entry.has_windows_attributes = true;
            entry.windows_attributes = (mode << 16) | 0x8000;
            writer.push_archive_entry(entry, Some(bytes))?;
        }
        Ok(writer.finish()?.into_inner())
    }

    fn zip() -> Result<Vec<u8>> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for ((name, bytes), mode) in [(RUN, 0o755), (TEXT, 0o644)] {
            let options = zip::write::SimpleFileOptions::default()
                .system(zip::System::Unix)
                .unix_permissions(mode);
            writer.start_file(name, options)?;
            writer.write_all(bytes)?;
        }
        Ok(writer.finish()?.into_inner())
    }

    /// The same two files in each kind.
    pub fn one_of_each() -> Result<[Vec<u8>; 3]> {
        Ok([zip()?, seven_zip()?, tar_gz()?])
    }

    #[test]
    fn every_kind_reads_the_same() -> Result<()> {
        for archive in one_of_each()? {
            let all = files(&archive, &mut |_| Ok(true))?;
            let seen: Vec<_> = all
                .iter()
                .map(|f| ((f.name.as_str(), f.bytes.as_slice()), f.executable))
                .collect();
            assert_eq!(seen, [(RUN, true), (TEXT, false)], "{:?}", kind(&archive));
            let some = files(&archive, &mut |name| Ok(name == TEXT.0))?;
            assert_eq!(some.len(), 1);
            assert!(files(&archive, &mut |_| bail!("no")).is_err());
        }
        assert!(files(b"Rar!", &mut |_| Ok(true)).is_err());
        Ok(())
    }
}
