//! Turns a list of mods into the packages each game gets.

use crate::app_id::AppId;
use crate::dependency::Dependency;
use crate::package_id::PackageId;
use crate::recipe::Package;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// By package name, so each package is in a game once.
pub type Packages = BTreeMap<PackageId, Package>;

/// Each mod goes, with everything it requires, into the one game it leads to.
pub fn by_game<'a>(
    mods: impl Iterator<Item = &'a PackageId> + Clone,
    package: impl Fn(&PackageId) -> Result<Package>,
) -> Result<BTreeMap<AppId, Packages>> {
    let all = closure(mods.clone(), package)?;
    let mut games: BTreeMap<AppId, Packages> = BTreeMap::new();
    for id in mods {
        let needed = closure([id].into_iter(), |id| {
            all.get(id).cloned().context("not loaded")
        })?;
        games
            .entry(game_of(id, &needed)?)
            .or_default()
            .extend(needed);
    }
    Ok(games)
}

fn game_of(id: &PackageId, needed: &Packages) -> Result<AppId> {
    let games: BTreeSet<AppId> = needed
        .values()
        .flat_map(|p| &p.recipe.requires)
        .filter_map(steam)
        .collect();
    match (games.first(), games.last()) {
        (Some(one), Some(other)) if one == other => Ok(*one),
        (Some(one), Some(other)) => bail!("{id} leads to two games, {one} and {other}"),
        (None, _) | (_, None) => {
            bail!("{id} doesn't say which game it's for; list a mod that needs it instead")
        }
    }
}

fn steam(dep: &Dependency) -> Option<AppId> {
    match dep {
        Dependency::Steam(app) => Some(*app),
        Dependency::Package(_) => None,
    }
}

/// Every package reachable from `roots`. Loops are fine: order doesn't matter, because
/// packages never overwrite each other's files.
fn closure<'a>(
    roots: impl Iterator<Item = &'a PackageId>,
    package: impl Fn(&PackageId) -> Result<Package>,
) -> Result<Packages> {
    let mut found = Packages::new();
    let mut todo: Vec<(PackageId, String)> = roots
        .map(|id| (id.clone(), "your list".to_owned()))
        .collect();
    while let Some((id, wanted_by)) = todo.pop() {
        if found.contains_key(&id) {
            continue;
        }
        let p = package(&id).with_context(|| format!("package {id}, required by {wanted_by}"))?;
        for dep in &p.recipe.requires {
            match dep {
                Dependency::Package(dep) => todo.push((dep.clone(), id.to_string())),
                Dependency::Steam(_) => {}
            }
        }
        found.insert(id, p);
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(id: &PackageId) -> Result<Package> {
        let requires = match id.to_string().as_str() {
            "t/song" => r#"["steam/1", "t/menu", "t/loader"]"#,
            "t/menu" => r#"["steam/1", "t/loader"]"#,
            "t/other-game" => r#"["steam/2", "t/loader"]"#,
            "t/mixed" => r#"["steam/2", "t/menu"]"#,
            "t/loader" => "[]",
            "t/ping" => r#"["steam/1", "t/pong"]"#,
            "t/pong" => r#"["t/ping"]"#,
            other => bail!("no {other}"),
        };
        let recipe = toml::from_str(&format!("version='1'\ndescription=''\nrequires={requires}"))?;
        Ok(Package {
            id: id.clone(),
            local: None,
            recipe,
        })
    }

    fn plan(mods: &[&str]) -> Result<Vec<String>> {
        let ids = mods
            .iter()
            .map(|m| PackageId::try_from((*m).to_owned()))
            .collect::<Result<Vec<_>>>()?;
        let games = by_game(ids.iter(), fake)?;
        let line = |(app, packages): (&AppId, &Packages)| {
            let names: Vec<String> = packages.keys().map(ToString::to_string).collect();
            format!("{app}: {}", names.join(" "))
        };
        Ok(games.iter().map(line).collect())
    }

    #[test]
    fn a_loader_goes_wherever_it_is_needed() -> Result<()> {
        assert_eq!(plan(&["t/song"])?, ["steam/1: t/loader t/menu t/song"]);
        assert_eq!(
            plan(&["t/song", "t/other-game"])?,
            [
                "steam/1: t/loader t/menu t/song",
                "steam/2: t/loader t/other-game"
            ]
        );
        assert_eq!(plan(&["t/pong"])?, ["steam/1: t/ping t/pong"]);
        Ok(())
    }

    #[test]
    fn a_mod_leads_to_exactly_one_game() {
        assert!(plan(&["t/loader"]).is_err(), "no game");
        assert!(plan(&["t/mixed"]).is_err(), "two games");
        assert!(plan(&["t/missing"]).is_err());
    }
}
