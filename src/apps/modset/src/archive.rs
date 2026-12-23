//! Picks a recipe's files out of its zip.

use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read as _};

/// Each wanted file's path in the game folder, and its contents.
pub fn pick(zip: &[u8], files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<(RelPath, Vec<u8>)>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(zip)).context("not a zip")?;
    let mut picked = Vec::new();
    let mut used = BTreeSet::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let path = RelPath::try_from(entry.name().to_owned())?;
        let mut contents = None;
        for (from, to) in files {
            let Some(dest) = relocate(&path, from, to) else {
                continue;
            };
            if dest.as_str().is_empty() {
                bail!("{from} is a file, so it needs a file name in the game folder");
            }
            if contents.is_none() {
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes)?;
                contents = Some(bytes);
            }
            used.insert(from);
            picked.push((dest, contents.clone().unwrap_or_default()));
        }
    }
    match files.keys().find(|from| !used.contains(from)) {
        Some(missing) => bail!("{missing} isn't in the archive"),
        None => Ok(picked),
    }
}
