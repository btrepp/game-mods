//! The names of the files in a pak, by folder.

use crate::reader::{Reader, count, number, text};
use anyhow::Result;

pub struct Folder<'a> {
    /// Its name, as it is in the pak.
    name: &'a [u8],
    files: Vec<File<'a>>,
}

pub struct File<'a> {
    name: &'a [u8],
    /// From the top of the game.
    pub path: String,
    /// Which entry of the index it is.
    pub entry: i32,
}

/// `mount` is the folder in the game that the pak's files go in.
pub fn read<'a>(from: &mut Reader<'a>, mount: &str) -> Result<Vec<Folder<'a>>> {
    let mut folders = Vec::new();
    for _ in 0..count(from)? {
        let (name, folder) = text(from)?;
        let mut files = Vec::new();
        for _ in 0..count(from)? {
            let (name, file) = text(from)?;
            files.push(File {
                name,
                path: path(&[mount, &folder, &file]),
                entry: number(from)?,
            });
        }
        folders.push(Folder { name, files });
    }
    Ok(folders)
}

/// Paths in paks go up from the game's program first, and folders can start or end with a slash.
fn path(parts: &[&str]) -> String {
    let parts = parts.iter().flat_map(|part| part.split('/'));
    let parts: Vec<&str> = parts
        .filter(|part| !matches!(*part, "" | "." | ".."))
        .collect();
    parts.join("/")
}

pub fn files<'a>(folders: &'a [Folder<'a>]) -> impl Iterator<Item = &'a File<'a>> {
    folders.iter().flat_map(|folder| &folder.files)
}

/// Without these entries.
pub fn write(folders: &[Folder], dropped: &[i32]) -> Result<Vec<u8>> {
    let mut all = i32::try_from(folders.len())?.to_le_bytes().to_vec();
    for Folder { name, files } in folders {
        let kept = files.iter().filter(|file| !dropped.contains(&file.entry));
        let kept: Vec<&File> = kept.collect();
        all.extend(*name);
        all.extend(i32::try_from(kept.len())?.to_le_bytes());
        for file in kept {
            all.extend(file.name);
            all.extend(file.entry.to_le_bytes());
        }
    }
    Ok(all)
}
