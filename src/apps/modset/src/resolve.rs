//! A list of mods plus everything they require.

use crate::app_id::AppId;
use crate::manifest::{Package, Target};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::fmt::Display;

/// By name, so a game gets one of each and mods share it.
pub type Packages = BTreeMap<PackageId, Package>;

/// Loops are fine: order doesn't matter, because packages never overwrite each other's files.
pub fn packages<'a>(
    mods: impl Iterator<Item = &'a PackageId>,
    package: impl Fn(&PackageId) -> Result<Package>,
) -> Result<Packages> {
    let mut found = Packages::new();
    let mut todo: Vec<(PackageId, String)> = mods
        .map(|id| (id.clone(), "your list".to_owned()))
        .collect();
    while let Some((id, wanted_by)) = todo.pop() {
        if found.contains_key(&id) {
            continue;
        }
        let p = package(&id).with_context(|| format!("{id}, required by {wanted_by}"))?;
        if let Some(by_hand) = &p.manifest.by_hand {
            bail!("modset can't install {id} yet: {by_hand}");
        }
        todo.extend(
            p.manifest
                .requires
                .keys()
                .map(|dep| (dep.clone(), id.to_string())),
        );
        found.insert(id, p);
    }
    Ok(found)
}

/// The game they're all for, if any of them says.
pub fn steam_app(packages: &Packages) -> Result<Option<AppId>> {
    Ok(agreed(packages, |target| target.steam.as_ref())?.copied())
}

/// The folder with the game's program, if any of them says.
pub fn exe_dir(packages: &Packages) -> Result<Option<&RelPath>> {
    agreed(packages, |target| target.exe_dir.as_ref())
}

/// The one answer that every package gives, if it gives one.
fn agreed<T: PartialEq + Display>(
    packages: &Packages,
    get: impl Fn(&Target) -> Option<&T>,
) -> Result<Option<&T>> {
    let mut answers = packages
        .iter()
        .filter_map(|(id, p)| Some((id, get(&p.manifest.target)?)));
    let Some((first, answer)) = answers.next() else {
        return Ok(None);
    };
    match answers.find(|(_, other)| *other != answer) {
        Some((id, other)) => bail!("{first} has the target {answer}, but {id} has {other}"),
        None => Ok(Some(answer)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn fake(id: &PackageId) -> Result<Package> {
        let (game, requires) = match id.to_string().as_str() {
            "github:t/song" => (
                "target.steam = 1",
                "{ menu = 'github:t/menu', loader = 'github:t/loader' }",
            ),
            "github:t/menu" => ("target.steam = 1", "{ loader = 'github:t/loader' }"),
            "github:t/mixed" => ("target.steam = 2", "{ menu = 'github:t/menu' }"),
            "github:t/loader" => ("", "{}"),
            "github:t/ping" => ("", "{ pong = 'github:t/pong' }"),
            "github:t/pong" => ("", "{ ping = 'github:t/ping' }"),
            other => bail!("no {other}"),
        };
        let manifest = toml::from_str(&format!("description = ''\nrequires = {requires}\n{game}"))?;
        Ok(Package {
            origin: Origin::Local("".into()),
            manifest,
        })
    }

    fn resolve(name: &str) -> Result<Packages> {
        packages([&PackageId::try_from(name.to_owned())?].into_iter(), fake)
    }

    #[test]
    fn follows_mods_that_need_mods_once() -> Result<()> {
        let names = |p: &Packages| p.keys().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            names(&resolve("github:t/song")?),
            ["github:t/loader", "github:t/menu", "github:t/song"]
        );
        assert_eq!(
            names(&resolve("github:t/ping")?),
            ["github:t/ping", "github:t/pong"]
        );
        assert!(resolve("github:t/missing").is_err());
        Ok(())
    }

    #[test]
    fn mods_agree_on_the_game() -> Result<()> {
        assert_eq!(steam_app(&resolve("github:t/song")?)?, Some(AppId(1)));
        assert_eq!(steam_app(&resolve("github:t/loader")?)?, None);
        assert!(steam_app(&resolve("github:t/mixed")?).is_err());
        Ok(())
    }
}
