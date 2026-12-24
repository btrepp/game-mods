//! Packages in archives: a package's manifest, and the files it wants.

use crate::manifest::{self, Manifest};
use crate::rel_path::{RelPath, relocate};
use crate::unpack;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// A package as downloaded: an archive, or only a `modset.toml`.
pub struct Opened {
    /// The folder in the archive that has the manifest: the top, or one below it.
    pub root: Option<RelPath>,
    pub manifest: Manifest,
}

pub fn open(package: &[u8]) -> Result<Opened> {
    if unpack::kind(package).is_some() {
        return open_archive(package);
    }
    let text = std::str::from_utf8(package).ok();
    let manifest = text
        .context("it isn't text")
        .and_then(|text| Ok(toml::from_str(text)?))
        .with_context(|| format!("neither a {} file nor a {}", unpack::KINDS, manifest::FILE))?;
    Ok(Opened {
        root: None,
        manifest,
    })
}

fn open_archive(archive: &[u8]) -> Result<Opened> {
    let mut manifests = unpack::files(archive, &mut |name| Ok(root(name).is_some()))?.into_iter();
    let (file, root) = manifests
        .next()
        .and_then(|file| Some((root(&file.name)?, file)))
        .map(|(root, file)| (file, root))
        .with_context(|| format!("not a modset package: it has no {}", manifest::FILE))?;
    if manifests.next().is_some() {
        bail!("it has more than one {}", manifest::FILE);
    }
    let manifest = std::str::from_utf8(&file.bytes)
        .map_err(anyhow::Error::from)
        .and_then(|text| Ok(toml::from_str(text)?))
        .with_context(|| format!("its {}", file.name))?;
    Ok(Opened {
        root: Some(root),
        manifest,
    })
}

fn root(name: &str) -> Option<RelPath> {
    match name.split_once('/') {
        None if name == manifest::FILE => Some(RelPath::folder()),
        Some((folder, file)) if file == manifest::FILE => folder.to_owned().try_into().ok(),
        None | Some(_) => None,
    }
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
    if path.as_str() == manifest::FILE {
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
        let opened = open(b"description = 'x'\nplatform.any = {}")?;
        assert!(opened.root.is_none());
        assert_eq!(opened.manifest.description, "x");
        for bad in [b"<html></html>".as_slice(), b"PK, not really", b"\xff"] {
            assert!(open(bad).is_err());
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
            let opened = open(&archive)?;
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
        let found = |name| root(name).map(|r| r.to_string());
        assert_eq!(found("modset.toml").as_deref(), Some("."));
        assert_eq!(found("song/modset.toml").as_deref(), Some("song"));
        assert_eq!(found("song/deep/modset.toml"), None);
        assert_eq!(found("../modset.toml"), None);
        assert_eq!(found("song/other.toml"), None);
    }
}
