//! The index: `packages/<owner>/<name>/<version>.toml` and `games/<name>.toml`, in a
//! folder on disk or in a zip on the web (such as GitHub's zip of a repository).

use crate::digest;
use crate::download;
use crate::game_id::GameId;
use crate::manifest::{GameManifest, Manifest, Origin, Package};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};

const DEFAULT: &str = "https://github.com/btrepp/game-mods/archive/refs/heads/main.zip";
const MAX_ZIP: u64 = 256 << 20;

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "String")]
pub enum Location {
    /// A zip with an `index` folder, at the top or in the zip's one top folder.
    Zip(String),
    Folder(PathBuf),
}

impl Default for Location {
    fn default() -> Self {
        Self::Zip(DEFAULT.to_owned())
    }
}

impl TryFrom<String> for Location {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text.starts_with("https://") {
            Ok(Self::Zip(text))
        } else if Path::new(&text).is_absolute() {
            Ok(Self::Folder(text.into()))
        } else {
            bail!("index {text:?} must be an https:// link to a zip or an absolute path")
        }
    }
}

/// Every file's text by its path in the index, parsed only when looked up, so one bad
/// package doesn't stop the others.
pub struct Index(BTreeMap<String, String>);

pub fn load(location: &Location) -> Result<Index> {
    match location {
        Location::Zip(url) => {
            from_zip(&download::get(url, MAX_ZIP)?).with_context(|| format!("index {url}"))
        }
        Location::Folder(dir) => {
            from_folder(dir).with_context(|| format!("index {}", dir.display()))
        }
    }
}

fn from_zip(bytes: &[u8]) -> Result<Index> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).context("not a zip")?;
    let mut files = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(path) = path_in_index(entry.name()).map(str::to_owned) else {
            continue;
        };
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .with_context(|| path.clone())?;
        files.insert(path, text);
    }
    if files.is_empty() {
        bail!("it has no index folder")
    } else {
        Ok(Index(files))
    }
}

fn path_in_index(name: &str) -> Option<&str> {
    let inside = name
        .strip_prefix("index/")
        .or_else(|| name.split_once('/')?.1.strip_prefix("index/"));
    inside.filter(|path| path.ends_with(".toml"))
}

fn from_folder(root: &Path) -> Result<Index> {
    let (mut files, mut todo) = (BTreeMap::new(), vec![root.to_owned()]);
    while let Some(dir) = todo.pop() {
        for entry in dir.read_dir()? {
            let path = entry?.path();
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "toml") {
                let parts = path
                    .strip_prefix(root)?
                    .iter()
                    .map(|part| part.to_string_lossy());
                files.insert(
                    parts.collect::<Vec<_>>().join("/"),
                    std::fs::read_to_string(&path)?,
                );
            }
        }
    }
    Ok(Index(files))
}

pub fn game(index: &Index, id: &GameId) -> Result<GameManifest> {
    let file = format!("games/{id}.toml");
    let text = index
        .0
        .get(&file)
        .with_context(|| format!("no game {id} in the index"))?;
    toml::from_str(text).with_context(|| format!("index file {file}"))
}

/// Every version of a package.
pub fn versions(index: &Index, id: &PackageId) -> Result<Vec<Package>> {
    let folder = format!("packages/{id}/");
    let files = index
        .0
        .range(folder.clone()..)
        .take_while(|(file, _)| file.starts_with(&folder));
    files
        .map(|(file, text)| package(id, file, text).with_context(|| format!("index file {file}")))
        .collect()
}

fn package(id: &PackageId, file: &str, text: &str) -> Result<Package> {
    let manifest: Manifest = toml::from_str(text)?;
    let about = &manifest.package;
    if about.name != *id || !file.ends_with(&format!("/{}.toml", about.version)) {
        bail!(
            "it's {} {}, so it's in the wrong place",
            about.name,
            about.version
        );
    }
    Ok(Package {
        origin: Origin::Index(digest::of(text.as_bytes())),
        manifest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_index_in_a_repository_zip() {
        assert_eq!(
            path_in_index("game-mods-main/index/games/a.toml"),
            Some("games/a.toml")
        );
        assert_eq!(path_in_index("index/games/a.toml"), Some("games/a.toml"));
        assert_eq!(path_in_index("game-mods-main/src/index/games/a.toml"), None);
        assert_eq!(path_in_index("game-mods-main/index/README.md"), None);
    }
}
