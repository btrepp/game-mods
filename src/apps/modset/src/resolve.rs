//! A list of mods plus everything they require.

use crate::app_id::AppId;
use crate::manifest::{GameFacts, Package};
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
    Ok(agreed(packages, "steam", |game| game.steam.as_ref())?.copied())
}

/// The folder with the game's program, if any of them says.
pub fn exe_dir(packages: &Packages) -> Result<Option<&RelPath>> {
    agreed(packages, "exe-dir", |game| game.exe_dir.as_ref())
}

/// The one answer that every game package gives, if it gives one.
fn agreed<'a, T: PartialEq + Display>(
    packages: &'a Packages,
    key: &str,
    get: impl Fn(&'a GameFacts) -> Option<&'a T>,
) -> Result<Option<&'a T>> {
    let mut answers = packages
        .iter()
        .filter_map(|(id, p)| Some((id, get(p.manifest.game.as_ref()?)?)));
    let Some((first, answer)) = answers.next() else {
        return Ok(None);
    };
    match answers.find(|(_, other)| *other != answer) {
        Some((id, other)) => bail!(
            "these mods are for different games: {first} has {key} = {answer}, but {id} has \
             {other}; if it's the same game, put game.{key} = … at the top of your list"
        ),
        None => Ok(Some(answer)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn fake(id: &PackageId) -> Result<Package> {
        let requires = match id.to_string().as_str() {
            "github:t/song" => "menu loader one",
            "github:t/menu" => "loader one",
            "github:t/mixed" => "menu two",
            "github:t/ping" => "pong",
            "github:t/pong" => "ping",
            "github:t/loader" | "github:t/one" | "github:t/two" => "",
            other => bail!("no {other}"),
        };
        let mut text = match id.to_string().as_str() {
            "github:t/one" => "description = ''\ngame.steam = 1\n",
            "github:t/two" => "description = ''\ngame.steam = 2\n",
            _ => "description = ''\nplatform.any = {}\n",
        }
        .to_owned();
        for name in requires.split_whitespace() {
            text.push_str(&format!("requires.{name} = 'github:t/{name}'\n"));
        }
        Ok(Package {
            origin: Origin::Local("".into()),
            manifest: toml::from_str(&text)?,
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
            [
                "github:t/loader",
                "github:t/menu",
                "github:t/one",
                "github:t/song"
            ]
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
