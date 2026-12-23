//! A list of mods plus everything they require.

use crate::app_id::AppId;
use crate::manifest::Package;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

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
                .iter()
                .map(|dep| (dep.clone(), id.to_string())),
        );
        found.insert(id, p);
    }
    Ok(found)
}

/// The game they're all for, if any of them says.
pub fn steam_app(packages: &Packages) -> Result<Option<AppId>> {
    let mut games = packages
        .iter()
        .filter_map(|(id, p)| Some((id, p.manifest.game?.steam)));
    let Some((first, app)) = games.next() else {
        return Ok(None);
    };
    match games.find(|(_, other)| *other != app) {
        Some((id, other)) => bail!("{first} is for {app}, but {id} is for {other}"),
        None => Ok(Some(app)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn fake(id: &PackageId) -> Result<Package> {
        let (game, requires) = match id.to_string().as_str() {
            "t/song" => ("game.steam = 1", r#"["t/menu", "t/loader"]"#),
            "t/menu" => ("game.steam = 1", r#"["t/loader"]"#),
            "t/mixed" => ("game.steam = 2", r#"["t/menu"]"#),
            "t/loader" => ("", "[]"),
            "t/ping" => ("", r#"["t/pong"]"#),
            "t/pong" => ("", r#"["t/ping"]"#),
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
        assert_eq!(names(&resolve("t/song")?), ["t/loader", "t/menu", "t/song"]);
        assert_eq!(names(&resolve("t/ping")?), ["t/ping", "t/pong"]);
        assert!(resolve("t/missing").is_err());
        Ok(())
    }

    #[test]
    fn mods_agree_on_the_game() -> Result<()> {
        assert_eq!(steam_app(&resolve("t/song")?)?, Some(AppId(1)));
        assert_eq!(steam_app(&resolve("t/loader")?)?, None);
        assert!(steam_app(&resolve("t/mixed")?).is_err());
        Ok(())
    }
}
