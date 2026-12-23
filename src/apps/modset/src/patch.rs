//! `[patch]`: where to really get something, whoever asked for it.

use crate::app_id::{self, AppId};
use crate::link::Link;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackagePlace {
    Package(PackageId),
    /// Has a `modset.toml`.
    Folder(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum GamePlace {
    Steam(AppId),
    Folder(PathBuf),
}

/// Each is one step: what something is swapped for isn't looked up again.
#[derive(Debug, Default, Deserialize)]
#[serde(try_from = "BTreeMap<String, String>")]
pub struct Patches {
    /// Links here also swap the download that a package points at.
    pub packages: BTreeMap<PackageId, PackagePlace>,
    pub games: BTreeMap<AppId, GamePlace>,
}

impl TryFrom<BTreeMap<String, String>> for Patches {
    type Error = anyhow::Error;
    fn try_from(table: BTreeMap<String, String>) -> Result<Self> {
        let mut patches = Self::default();
        for (what, to) in table {
            let context = format!("patch for {what}");
            if what.starts_with(app_id::PREFIX) {
                patches
                    .games
                    .insert(what.try_into()?, to.try_into().context(context)?);
            } else {
                patches
                    .packages
                    .insert(what.try_into()?, to.try_into().context(context)?);
            }
        }
        Ok(patches)
    }
}

impl TryFrom<String> for PackagePlace {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match folder(&text) {
            Some(folder) => Ok(Self::Folder(folder)),
            None => Ok(Self::Package(text.try_into()?)),
        }
    }
}

impl TryFrom<String> for GamePlace {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        match folder(&text) {
            Some(folder) => Ok(Self::Folder(folder)),
            None => Ok(Self::Steam(
                text.try_into().context("nor is it a folder's full path")?,
            )),
        }
    }
}

impl From<GamePlace> for String {
    fn from(place: GamePlace) -> Self {
        match place {
            GamePlace::Steam(app) => app.to_string(),
            GamePlace::Folder(folder) => folder.to_string_lossy().into_owned(),
        }
    }
}

fn folder(text: &str) -> Option<PathBuf> {
    let path = PathBuf::from(text);
    (path.is_absolute() || path.starts_with(".") || path.starts_with("..")).then_some(path)
}

/// Makes relative folders relative to the list's folder.
pub fn anchor(patches: &mut Patches, game: Option<&mut GamePlace>, base: &Path) {
    for place in patches.packages.values_mut() {
        match place {
            PackagePlace::Folder(folder) => *folder = base.join(&folder),
            PackagePlace::Package(_) => {}
        }
    }
    for place in patches.games.values_mut().chain(game) {
        match place {
            GamePlace::Folder(folder) => *folder = base.join(&folder),
            GamePlace::Steam(_) => {}
        }
    }
}

/// Where to download `link` from. Only another link will do, since the checksum stays.
pub fn mirror<'a>(patches: &'a Patches, link: &'a Link) -> Result<&'a Link> {
    match patches.packages.get(&PackageId::Link(link.clone())) {
        None => Ok(link),
        Some(PackagePlace::Package(PackageId::Link(mirror))) => Ok(mirror),
        Some(PackagePlace::Package(PackageId::GitHub(_)) | PackagePlace::Folder(_)) => {
            bail!("the patch for {link} has to be another link to the same file")
        }
    }
}

pub fn game(patches: &Patches, place: GamePlace) -> GamePlace {
    match &place {
        GamePlace::Steam(app) => patches.games.get(app).cloned().unwrap_or(place),
        GamePlace::Folder(_) => place,
    }
}

/// Patches for things nothing asked for, which are probably typos.
pub fn unused(patches: &Patches, packages: &Packages, game: Option<&GamePlace>) -> Vec<String> {
    let source = |id: &PackageId| {
        let links = packages.values().filter_map(|p| p.manifest.source.as_ref());
        links
            .into_iter()
            .any(|source| *id == PackageId::Link(source.url.clone()))
    };
    let unused = patches
        .packages
        .keys()
        .filter(|id| !packages.contains_key(*id) && !source(id));
    let games = patches
        .games
        .keys()
        .filter(|app| game != Some(&GamePlace::Steam(**app)));
    unused
        .map(ToString::to_string)
        .chain(games.map(ToString::to_string))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_packages_downloads_and_games() -> Result<()> {
        let mut patches: Patches = toml::from_str(
            r#"
            "github:a/song" = "./dev"
            "github:a/loader" = "https://my.host/loader.zip"
            "https://official/x.zip" = "https://my.host/x.zip"
            "https://official/y.zip" = "/a/folder"
            "steam:1" = "/games/one"
            "#,
        )?;
        anchor(&mut patches, None, Path::new("/lists"));
        let song = patches
            .packages
            .get(&"github:a/song".to_owned().try_into()?);
        assert_eq!(song, Some(&PackagePlace::Folder("/lists/./dev".into())));
        let link = |text: &str| Link::try_from(text.to_owned());
        assert_eq!(
            mirror(&patches, &link("https://official/x.zip")?)?,
            &link("https://my.host/x.zip")?
        );
        assert_eq!(
            mirror(&patches, &link("https://official/z.zip")?)?,
            &link("https://official/z.zip")?
        );
        assert!(mirror(&patches, &link("https://official/y.zip")?).is_err());
        assert_eq!(
            game(&patches, GamePlace::Steam(AppId(1))),
            GamePlace::Folder("/games/one".into())
        );
        assert_eq!(
            game(&patches, GamePlace::Steam(AppId(2))),
            GamePlace::Steam(AppId(2))
        );
        assert_eq!(
            unused(
                &patches,
                &Packages::new(),
                Some(&GamePlace::Steam(AppId(1)))
            )
            .len(),
            4
        );
        Ok(())
    }

    #[test]
    fn refuses_what_does_not_say_where() {
        for bad in [
            r#""steam:1" = "gog:5""#,
            r#""song" = "/x""#,
            r#""github:a/b" = "dev""#,
            r#""steam:x" = "/x""#,
        ] {
            assert!(toml::from_str::<Patches>(bad).is_err(), "{bad}");
        }
    }
}
