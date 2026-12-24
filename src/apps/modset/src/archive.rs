//! Packages in archives: a package's manifest, and the files it wants.

use crate::definition::{self, Definition, File};
use crate::rel_path::{RelPath, relocate};
use crate::unpack;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// A package as downloaded: an archive, or only the file that says what it is.
pub struct Opened {
    /// The folder in the archive that has the definition: the top, or one below it.
    pub root: Option<RelPath>,
    pub definition: Definition,
}

/// `alone` is which file it is, if it's not an archive.
pub fn open(package: &[u8], alone: File) -> Result<Opened> {
    if unpack::kind(package).is_some() {
        return open_archive(package);
    }
    let definition = definition::read(&[(alone, package.to_vec())])
        .with_context(|| format!("it isn't a {} file, so it's read as text", unpack::KINDS))?;
    Ok(Opened {
        root: None,
        definition,
    })
}

fn open_archive(archive: &[u8]) -> Result<Opened> {
    let (mut top, mut files) = (None, Vec::new());
    for found in unpack::files(archive, &mut |name| Ok(root(name).is_some()))? {
        if let Some((folder, file)) = root(&found.name) {
            if top.get_or_insert_with(|| folder.clone()) != &folder {
                bail!("it has packages in several folders");
            }
            files.push((file, found.bytes));
        }
    }
    Ok(Opened {
        root: top,
        definition: definition::read(&files)?,
    })
}

/// The package's folder in an archive, if this is the file that says what it is.
fn root(name: &str) -> Option<(RelPath, File)> {
    let (folder, file) = match name.split_once('/') {
        None => (RelPath::folder(), name),
        Some((folder, file)) => (folder.to_owned().try_into().ok()?, file),
    };
    Some((folder, definition::called(file)?))
}

/// A wanted file.
pub struct Picked {
    /// Its path in the game folder.
    pub path: RelPath,
    pub bytes: Vec<u8>,
    pub executable: bool,
}

/// The wanted files, given where each goes in the game folder.
pub fn pick(
    archive: &[u8],
    root: &RelPath,
    files: &BTreeMap<RelPath, RelPath>,
) -> Result<Vec<Picked>> {
    let mut used = BTreeSet::new();
    let unpacked = unpack::files(archive, &mut |name| {
        let wanted = destinations(name, root, files)?;
        used.extend(wanted.iter().map(|(from, _)| *from));
        Ok(!wanted.is_empty())
    })?;
    if let Some(missing) = files.keys().find(|from| !used.contains(from)) {
        bail!("{missing} isn't in the archive");
    }
    let mut picked = Vec::new();
    for file in unpacked {
        for (_, path) in destinations(&file.name, root, files)? {
            picked.push(Picked {
                path,
                bytes: file.bytes.clone(),
                executable: file.executable,
            });
        }
    }
    Ok(picked)
}

/// Where a file in the archive goes, by which of `files` says so.
fn destinations<'a>(
    name: &str,
    root: &RelPath,
    files: &'a BTreeMap<RelPath, RelPath>,
) -> Result<Vec<(&'a RelPath, RelPath)>> {
    let path = RelPath::try_from(name.to_owned())?;
    // Paths are relative to `root`; anything outside it isn't part of the package.
    let Some(path) = relocate(&path, root, &RelPath::folder()) else {
        return Ok(Vec::new());
    };
    if definition::called(path.as_str()).is_some() {
        return Ok(Vec::new());
    }
    let found = files
        .iter()
        .filter_map(|(from, to)| Some((from, relocate(&path, from, to)?)));
    let found: Vec<_> = found.collect();
    match found.iter().find(|(_, dest)| dest.as_str().is_empty()) {
        Some((from, _)) => bail!("{from} is a file, so it needs a file name in the game folder"),
        None => Ok(found),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_on_its_own_is_a_package() -> Result<()> {
        let opened = open(b"description = 'x'", File::Mod)?;
        assert!(opened.root.is_none());
        assert_eq!(opened.definition.manifest.description, "x");
        for bad in [b"<html></html>".as_slice(), b"PK, not really", b"\xff"] {
            assert!(open(bad, File::Mod).is_err());
        }
        Ok(())
    }

    #[test]
    fn picks_from_every_kind() -> Result<()> {
        let files = BTreeMap::from([(
            "run.sh".to_owned().try_into()?,
            "bin/go.sh".to_owned().try_into()?,
        )]);
        for archive in unpack::tests::one_of_each()? {
            let opened = open(&archive, File::Mod)?;
            let root = opened.root.context("it's an archive")?;
            let picked = pick(&archive, &root, &files)?;
            let paths: Vec<_> = picked
                .iter()
                .map(|p| (p.path.as_str(), p.executable))
                .collect();
            assert_eq!(paths, [("bin/go.sh", true)]);
        }
        Ok(())
    }

    #[test]
    fn the_manifest_is_at_the_top_or_one_below() {
        let found = |name| root(name).map(|(folder, _)| folder.to_string());
        assert_eq!(found("modset.toml").as_deref(), Some("."));
        assert_eq!(found("song/game.toml").as_deref(), Some("song"));
        assert_eq!(found("song/deep/modset.toml"), None);
        assert_eq!(found("../modset.toml"), None);
        assert_eq!(found("song/other.toml"), None);
    }
}
