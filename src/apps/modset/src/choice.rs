//! What a list says about each mod, and about where the game is.

use crate::app_id::AppId;
use crate::link::Link;
use crate::package_id::PackageId;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// By package. What's chosen holds for that package whoever asks for it.
pub type Choices = BTreeMap<PackageId, Choice>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Written")]
pub struct Choice {
    /// Off, it's still installed if a mod requires it.
    pub enabled: bool,
    /// Where to get it instead.
    pub place: Option<PackagePlace>,
    /// A mirror of the download it points at.
    pub source: Option<Link>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackagePlace {
    Package(PackageId),
    /// Has a `modset.toml`.
    Folder(PathBuf),
}

/// `"steam:4452700"`, or `{ path = "…" }` for a copy that isn't Steam's.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(
    untagged,
    expecting = "expected \"steam:<app ID>\" or { path = \"…\" }"
)]
pub enum GamePlace {
    Steam(AppId),
    Folder(GameFolder),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameFolder {
    pub path: PathBuf,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "expected true, false, or a table with any of path, from, source and enabled"
)]
enum Written {
    Enabled(bool),
    Table(Table),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    path: Option<PathBuf>,
    from: Option<PackageId>,
    source: Option<Link>,
    enabled: Option<bool>,
}

impl TryFrom<Written> for Choice {
    type Error = anyhow::Error;
    fn try_from(written: Written) -> Result<Self> {
        let table = match written {
            Written::Enabled(enabled) => {
                return Ok(Self {
                    enabled,
                    place: None,
                    source: None,
                });
            }
            Written::Table(table) => table,
        };
        let place = match (table.path, table.from) {
            (Some(_), Some(_)) => bail!("it can't come from both a path and somewhere else"),
            (Some(path), None) => Some(PackagePlace::Folder(path)),
            (None, Some(from)) => Some(PackagePlace::Package(from)),
            (None, None) => None,
        };
        Ok(Self {
            enabled: table.enabled.unwrap_or(true),
            place,
            source: table.source,
        })
    }
}

/// Makes relative paths relative to the list's folder.
pub fn anchor(choices: &mut Choices, target: Option<&mut GamePlace>, base: &Path) {
    for choice in choices.values_mut() {
        if let Some(PackagePlace::Folder(path)) = &mut choice.place {
            *path = base.join(&path);
        }
    }
    if let Some(GamePlace::Folder(folder)) = target {
        folder.path = base.join(&folder.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_where_to_get_things() -> Result<()> {
        let mut choices: Choices = toml::from_str(
            r#"
            "github:a/song" = { path = "dev" }
            "github:a/loader" = { from = "https://my.host/loader.zip", enabled = false }
            "github:a/other" = { source = "https://my.host/x.zip" }
            "#,
        )?;
        anchor(&mut choices, None, Path::new("/lists"));
        let get =
            |name: &str| Ok::<_, anyhow::Error>(choices.get(&name.to_owned().try_into()?).cloned());
        let song = Choice {
            enabled: true,
            place: Some(PackagePlace::Folder("/lists/dev".into())),
            source: None,
        };
        assert_eq!(get("github:a/song")?, Some(song));
        assert_eq!(get("github:a/loader")?.map(|c| c.enabled), Some(false));
        assert_eq!(
            get("github:a/other")?.map(|c| c.source.is_some()),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        for bad in [
            "3",
            "{ pth = '/x' }",
            "{ path = '/x', from = 'github:a/b' }",
            "{ from = 'a/b' }",
        ] {
            assert!(
                toml::from_str::<Choices>(&format!("'github:a/song' = {bad}")).is_err(),
                "{bad}"
            );
        }
    }
}
