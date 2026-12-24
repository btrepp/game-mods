//! Reads zips: a package's manifest, and the files it wants.

use crate::manifest::{self, Manifest};
use crate::rel_path::{RelPath, relocate};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read as _};

/// How every zip starts.
const ZIP_START: &[u8] = b"PK";

/// A package as downloaded: a zip, or only a `modset.toml`.
pub struct Opened {
    /// The folder in the zip that has the manifest: the top, or one below it.
    pub root: Option<RelPath>,
    pub manifest: Manifest,
}

pub fn open(package: &[u8]) -> Result<Opened> {
    if package.starts_with(ZIP_START) {
        return open_zip(package);
    }
    let text = std::str::from_utf8(package).ok();
    let manifest = text
        .context("it isn't text")
        .and_then(|text| Ok(toml::from_str(text)?))
        .with_context(|| format!("neither a zip nor a {}", manifest::FILE))?;
    Ok(Opened {
        root: None,
        manifest,
    })
}

fn open_zip(zip: &[u8]) -> Result<Opened> {
    let mut zip = zip::ZipArchive::new(Cursor::new(zip)).context("not a zip")?;
    let names: Vec<String> = zip.file_names().map(str::to_owned).collect();
    let mut roots = names.iter().filter_map(|name| Some((name, root(name)?)));
    let (name, root) = roots
        .next()
        .with_context(|| format!("not a modset package: it has no {}", manifest::FILE))?;
    if roots.next().is_some() {
        bail!("it has more than one {}", manifest::FILE);
    }
    let mut text = String::new();
    zip.by_name(name)?.read_to_string(&mut text)?;
    let manifest = toml::from_str(&text).with_context(|| format!("its {name}"))?;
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
pub fn pick(zip: &[u8], root: &RelPath, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(zip)).context("not a zip")?;
    let mut picked = Vec::new();
    let mut used = BTreeSet::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let path = RelPath::try_from(entry.name().to_owned())?;
        // Paths are relative to `root`; anything outside it isn't part of the package.
        let Some(path) = relocate(&path, root, &RelPath::folder()) else {
            continue;
        };
        if path.as_str() == manifest::FILE {
            continue;
        }
        let executable = entry.unix_mode().is_some_and(|mode| mode & 0o100 != 0);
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
            picked.push(Picked {
                path: dest,
                bytes: contents.clone().unwrap_or_default(),
                executable,
            });
        }
    }
    match files.keys().find(|from| !used.contains(from)) {
        Some(missing) => bail!("{missing} isn't in the archive"),
        None => Ok(picked),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_on_its_own_is_a_package() -> Result<()> {
        let opened = open(b"description = 'x'")?;
        assert!(opened.root.is_none());
        assert_eq!(opened.manifest.description, "x");
        for bad in [b"<html></html>".as_slice(), b"PK, not really", b"\xff"] {
            assert!(open(bad).is_err());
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
