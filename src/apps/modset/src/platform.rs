//! Which builds of a game a package has something for. It's the game's build that counts, not
//! the computer's: under Proton, a game on Linux is its Windows build.

use crate::choice::Choices;
use crate::manifest::{Package, Variant};
use crate::package_id::PackageId;
use crate::resolve::Packages;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    /// Every build that has no section of its own.
    Any,
    #[serde(rename = "linux-arm64")]
    LinuxArm64,
    #[serde(rename = "linux-x64")]
    LinuxX64,
    #[serde(rename = "linux-x86")]
    LinuxX86,
    #[serde(rename = "macos-arm64")]
    MacArm64,
    #[serde(rename = "macos-x64")]
    MacX64,
    #[serde(rename = "windows-arm64")]
    WindowsArm64,
    #[serde(rename = "windows-x64")]
    WindowsX64,
    #[serde(rename = "windows-x86")]
    WindowsX86,
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Any => "any",
            Self::LinuxArm64 => "linux-arm64",
            Self::LinuxX64 => "linux-x64",
            Self::LinuxX86 => "linux-x86",
            Self::MacArm64 => "macos-arm64",
            Self::MacX64 => "macos-x64",
            Self::WindowsArm64 => "windows-arm64",
            Self::WindowsX64 => "windows-x64",
            Self::WindowsX86 => "windows-x86",
        })
    }
}

/// A package, and what it has for this game.
#[derive(Clone, Copy, Debug)]
pub struct Chosen<'a> {
    pub package: &'a Package,
    pub variant: &'a Variant,
}

pub type AllChosen<'a> = BTreeMap<&'a PackageId, Chosen<'a>>;

/// What each package has for the game's build, or for the one the player says.
pub fn choose<'a>(
    packages: &'a Packages,
    choices: &Choices,
    game: Option<Platform>,
) -> Result<AllChosen<'a>> {
    let mut all = AllChosen::new();
    for (id, package) in packages {
        if package.manifest.platforms.is_empty() {
            continue; // nothing of its own to install
        }
        let choice = choices.get(id);
        let forced = choice.and_then(|choice| choice.platform);
        let has = &package.manifest.platforms;
        let variant = match forced {
            Some(platform) => has.get(&platform),
            None => game
                .and_then(|platform| has.get(&platform))
                .or_else(|| has.get(&Platform::Any)),
        };
        let Some(variant) = variant else {
            if choice.is_some_and(|choice| choice.external) {
                continue; // the player saw to it
            }
            let has: Vec<String> = has.keys().map(ToString::to_string).collect();
            let has = has.join(", ");
            match (forced, game) {
                (Some(platform), _) => bail!("{id} has nothing for {platform}, only for {has}"),
                (None, Some(game)) => bail!(
                    "{id} has nothing for this build of the game, which is {game}, only for {has}; \
                     to use one anyway, give it platform = \"…\" in your set's [override]"
                ),
                (None, None) => bail!(
                    "modset can't tell which build of the game this is, and {id} is only for \
                     {has}; give it platform = \"…\" in your set's [override]"
                ),
            }
        };
        all.insert(id, Chosen { package, variant });
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn command(platforms: &str, choice: &str, game: Option<Platform>) -> Result<Option<String>> {
        let id: PackageId = "github:t/a".to_owned().try_into()?;
        let package = Package {
            origin: Origin::Local("".into()),
            manifest: toml::from_str(&format!("description = ''\n{platforms}"))?,
        };
        let packages = Packages::from([(id, package)]);
        let choices = toml::from_str(&format!("'github:t/a' = {choice}"))?;
        let all = choose(&packages, &choices, game)?;
        let first = all.into_values().next();
        Ok(first.and_then(|chosen| chosen.variant.launch.command.clone()))
    }

    #[test]
    fn its_own_build_then_any() -> Result<()> {
        let both = "platform.any.launch.command = 'any'\nplatform.linux-x64.launch.command = 'lin'";
        let lin = "platform.linux-x64.launch.command = 'lin'";
        let (linux, windows) = (Some(Platform::LinuxX64), Some(Platform::WindowsX64));
        let is = |found: Result<Option<String>>, name: &str| {
            assert_eq!(found.ok().flatten().as_deref(), Some(name));
        };
        is(command(both, "{}", linux), "lin");
        is(command(both, "{}", windows), "any");
        is(command(both, "{}", None), "any");
        is(command(both, "{ platform = 'any' }", linux), "any");
        is(command(lin, "{ platform = 'linux-x64' }", windows), "lin");
        assert!(command(lin, "{}", windows).is_err());
        assert!(command(lin, "{}", None).is_err());
        assert!(command(lin, "{ platform = 'any' }", linux).is_err());
        Ok(())
    }

    #[test]
    fn names_read_back() -> Result<()> {
        for name in [
            "any",
            "linux-arm64",
            "linux-x64",
            "linux-x86",
            "macos-arm64",
            "macos-x64",
            "windows-arm64",
            "windows-x64",
            "windows-x86",
        ] {
            let read: BTreeMap<String, Platform> = toml::from_str(&format!("p = '{name}'"))?;
            assert_eq!(
                read.values().next().map(ToString::to_string).as_deref(),
                Some(name)
            );
        }
        Ok(())
    }
}
