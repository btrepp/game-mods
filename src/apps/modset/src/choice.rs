//! What a game's file changes about each package, and about where the game is.

use crate::app_id::AppId;
use crate::link::Link;
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::settings::Settings;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// By package. What's chosen holds for that package whoever asks for it.
pub type Choices = BTreeMap<PackageId, Choice>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Written")]
pub struct Choice {
    /// Where to get it instead.
    pub place: Option<PackagePlace>,
    /// A mirror of the download it points at.
    pub source: Option<Link>,
    /// The player installed its files some other way, so leave those to them.
    pub external: bool,
    /// Which of its builds to use, instead of the one for the game that's there.
    pub platform: Option<Platform>,
    /// Overrides for its settings file.
    pub settings: Settings,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackagePlace {
    Package(PackageId),
    /// Has a `modset.toml`.
    Folder(PathBuf),
}

/// `{ steam = 4452700 }`, or `{ path = "…" }` for a copy that isn't Steam's.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GamePlace {
    Steam(AppId),
    Path(PathBuf),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    path: Option<PathBuf>,
    from: Option<PackageId>,
    source: Option<Link>,
    #[serde(default)]
    external: bool,
    platform: Option<Platform>,
    #[serde(default)]
    settings: Settings,
}

impl TryFrom<Written> for Choice {
    type Error = anyhow::Error;
    fn try_from(written: Written) -> Result<Self> {
        let place = match (written.path, written.from) {
            (Some(_), Some(_)) => bail!("it can't come from both a path and somewhere else"),
            (Some(path), None) => Some(PackagePlace::Folder(path)),
            (None, Some(from)) => Some(PackagePlace::Package(from)),
            (None, None) => None,
        };
        if written.external && written.source.is_some() {
            bail!("it's external, so its download isn't used");
        }
        Ok(Self {
            place,
            source: written.source,
            external: written.external,
            platform: written.platform,
            settings: written.settings,
        })
    }
}

/// Makes relative paths relative to the list's folder.
pub fn anchor(choices: &mut Choices, game: Option<&mut GamePlace>, base: &Path) {
    for choice in choices.values_mut() {
        if let Some(PackagePlace::Folder(path)) = &mut choice.place {
            *path = base.join(&path);
        }
    }
    if let Some(GamePlace::Path(path)) = game {
        *path = base.join(&path);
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
            "github:a/loader" = { from = "https://my.host/loader.zip" }
            "github:a/other" = { source = "https://my.host/x.zip" }
            "#,
        )?;
        anchor(&mut choices, None, Path::new("/lists"));
        let get =
            |name: &str| Ok::<_, anyhow::Error>(choices.get(&name.to_owned().try_into()?).cloned());
        let song = Choice {
            place: Some(PackagePlace::Folder("/lists/dev".into())),
            source: None,
            external: false,
            platform: None,
            settings: Settings::new(),
        };
        assert_eq!(get("github:a/song")?, Some(song));
        assert_eq!(
            get("github:a/loader")?.map(|c| c.place.is_some()),
            Some(true)
        );
        assert_eq!(
            get("github:a/other")?.map(|c| c.source.is_some()),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        for bad in [
            "true",
            "{ enabled = true }",
            "{ pth = '/x' }",
            "{ path = '/x', from = 'github:a/b' }",
            "{ from = 'a/b' }",
            "{ platform = 'windows' }",
            "{ external = true, source = 'https://my.host/x.zip' }",
        ] {
            assert!(
                toml::from_str::<Choices>(&format!("'github:a/song' = {bad}")).is_err(),
                "{bad}"
            );
        }
    }
}
