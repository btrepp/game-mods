//! What a set changes about the packages it brings in: its `[override]`.

use crate::app_id::AppId;
use crate::link::Link;
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::version::At;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// By package. What's chosen holds for that package whoever asks for it.
pub type Choices = BTreeMap<PackageId, Choice>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Written")]
pub struct Choice {
    /// Where to get it instead.
    pub place: Option<PackagePlace>,
    /// Which version, whatever its mods were made with.
    pub at: Option<At>,
    /// A mirror of the download it points at.
    pub source: Option<Link>,
    /// The player installed its files some other way, so leave those to them.
    pub external: bool,
    /// Left out, although something requires it.
    pub off: bool,
    /// Which of its builds to use, instead of the one for the game that's there.
    pub platform: Option<Platform>,
    /// Where a game is, if that's not Steam's copy. Only for a game's package.
    pub game_path: Option<PathBuf>,
    /// Where it has the same files as one of these, its own are used.
    pub over: BTreeSet<PackageId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackagePlace {
    Package(PackageId),
    /// Has a `modset.toml`.
    Folder(PathBuf),
}

/// Where a game is: Steam's copy, or another.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GamePlace {
    Steam(AppId),
    Path(PathBuf),
}

#[derive(Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Written {
    path: Option<PathBuf>,
    from: Option<PackageId>,
    at: Option<At>,
    source: Option<Link>,
    #[serde(default)]
    external: bool,
    #[serde(default)]
    off: bool,
    platform: Option<Platform>,
    game_path: Option<PathBuf>,
    #[serde(default)]
    over: BTreeSet<PackageId>,
}

impl TryFrom<Written> for Choice {
    type Error = anyhow::Error;
    fn try_from(written: Written) -> Result<Self> {
        let only_off = Written {
            off: true,
            ..Written::default()
        };
        if written.off && written != only_off {
            bail!("it's off, so nothing else about it is used");
        }
        let place = match (written.path, written.from) {
            (Some(_), Some(_)) => bail!("it can't come from both a path and somewhere else"),
            (Some(path), None) => Some(PackagePlace::Folder(path)),
            (None, Some(from)) => Some(PackagePlace::Package(from)),
            (None, None) => None,
        };
        if written.at.is_some() && matches!(place, Some(PackagePlace::Folder(_))) {
            bail!("a folder has no versions, so leave out at");
        }
        if written.external && written.source.is_some() {
            bail!("it's external, so its download isn't used");
        }
        if written.external && !written.over.is_empty() {
            bail!("it's external, so its files can't go over another's");
        }
        Ok(Self {
            place,
            at: written.at,
            source: written.source,
            external: written.external,
            off: written.off,
            platform: written.platform,
            game_path: written.game_path,
            over: written.over,
        })
    }
}

/// Makes relative paths relative to the set's folder.
pub fn anchor(choices: &mut Choices, base: &Path) {
    for choice in choices.values_mut() {
        if let Some(PackagePlace::Folder(path)) = &mut choice.place {
            *path = base.join(&path);
        }
        if let Some(path) = &mut choice.game_path {
            *path = base.join(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_where_to_get_things() -> Result<()> {
        let mut choices: Choices = toml::from_str(
            r#"
            "git+https://a/r#song" = { path = "dev" }
            "git+https://a/r#loader" = { from = "git+https://my.host/loader" }
            "git+https://a/r#other" = { source = "https://my.host/x.zip" }
            "#,
        )?;
        anchor(&mut choices, Path::new("/lists"));
        let get =
            |name: &str| Ok::<_, anyhow::Error>(choices.get(&name.to_owned().try_into()?).cloned());
        let song = Choice {
            place: Some(PackagePlace::Folder("/lists/dev".into())),
            at: None,
            source: None,
            external: false,
            off: false,
            platform: None,
            game_path: None,
            over: BTreeSet::new(),
        };
        assert_eq!(get("git+https://a/r#song")?, Some(song));
        assert_eq!(
            get("git+https://a/r#loader")?.map(|c| c.place.is_some()),
            Some(true)
        );
        assert_eq!(
            get("git+https://a/r#other")?.map(|c| c.source.is_some()),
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
            "{ path = '/x', from = 'git+https://a/r#b' }",
            "{ path = '/x', at = 'newest' }",
            "{ at = '' }",
            "{ from = 'a/b' }",
            "{ platform = 'windows' }",
            "{ over = 'git+https://a/r#b' }",
            "{ external = true, over = ['git+https://a/r#b'] }",
            "{ off = true, external = true }",
            "{ external = true, source = 'https://my.host/x.zip' }",
        ] {
            assert!(
                toml::from_str::<Choices>(&format!("'git+https://a/r#song' = {bad}")).is_err(),
                "{bad}"
            );
        }
    }
}
