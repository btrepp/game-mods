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
    /// Every build. The others add to it.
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
#[derive(Clone, Debug)]
pub struct Chosen<'a> {
    pub package: &'a Package,
    /// What's for any build, then what's for this one. The later goes over the earlier.
    pub parts: Vec<&'a Variant>,
}

/// The launch command it has for this build.
pub fn command<'a>(chosen: &Chosen<'a>) -> Option<&'a String> {
    let mut commands = chosen.parts.iter().rev();
    commands.find_map(|part| part.launch.command.as_ref())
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
            continue; // a game
        }
        let choice = choices.get(id);
        let forced = choice.and_then(|choice| choice.platform);
        let has = &package.manifest.platforms;
        let any = has.get(&Platform::Any);
        let only_any = any.is_some() && has.len() == 1;
        let build = forced.or(game).filter(|build| *build != Platform::Any);
        let own = build.and_then(|build| has.get(&build));
        let fits = match (forced, game) {
            (Some(platform), _) => has.contains_key(&platform),
            (None, Some(_)) => own.is_some() || any.is_some(),
            // It may have something for this build, so leaving that out could break it.
            (None, None) => only_any,
        };
        if !fits {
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
                    "modset can't tell which build of the game this is, and {id} has files for \
                     {has}; give it platform = \"…\" in your set's [override]"
                ),
            }
        }
        let parts = any.into_iter().chain(own).collect();
        all.insert(id, Chosen { package, parts });
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn chosen(platforms: &str, choice: &str, game: Option<Platform>) -> Result<Option<String>> {
        let id: PackageId = "git+https://t/r#a".to_owned().try_into()?;
        let package = Package {
            origin: Origin::Local("".into()),
            lock: Vec::new(),
            manifest: toml::from_str(&format!("description = ''\n{platforms}"))?,
        };
        let packages = Packages::from([(id, package)]);
        let choices = toml::from_str(&format!("'git+https://t/r#a' = {choice}"))?;
        let all = choose(&packages, &choices, game)?;
        let first = all.into_values().next();
        Ok(first.and_then(|chosen| command(&chosen).cloned()))
    }

    #[test]
    fn a_build_goes_over_any() -> Result<()> {
        let both = "platform.any.launch.command = 'any'\nplatform.linux-x64.launch.command = 'lin'";
        let same = "platform.any.launch.command = 'any'\nplatform.linux-x64 = {}";
        let any = "platform.any.launch.command = 'any'";
        let lin = "platform.linux-x64.launch.command = 'lin'";
        let (linux, windows) = (Some(Platform::LinuxX64), Some(Platform::WindowsX64));
        let is = |found: Result<Option<String>>, name: &str| {
            assert_eq!(found.ok().flatten().as_deref(), Some(name));
        };
        is(chosen(both, "{}", linux), "lin");
        is(chosen(same, "{}", linux), "any");
        is(chosen(both, "{}", windows), "any");
        is(chosen(any, "{}", None), "any");
        is(chosen(both, "{ platform = 'any' }", linux), "any");
        is(chosen(lin, "{ platform = 'linux-x64' }", windows), "lin");
        assert!(chosen(both, "{}", None).is_err());
        assert!(chosen(lin, "{}", windows).is_err());
        assert!(chosen(lin, "{}", None).is_err());
        assert!(chosen(lin, "{ platform = 'any' }", linux).is_err());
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
