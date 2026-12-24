//! A list of mods plus everything they require.

use crate::manifest::{Game, GameFacts, Package, Variant, game_facts};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// By name, so a game gets one of each and mods share it.
pub type Packages = BTreeMap<PackageId, Package>;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Mod,
    Game,
}

/// The applied set, and everything it brings in. If it names a game, that goes over what its mods
/// say. Loops are fine: order doesn't matter, because packages never overwrite each other's files.
pub fn packages(
    set: &PackageId,
    package: impl Fn(&PackageId) -> Result<Package>,
) -> Result<Packages> {
    let mut found = Packages::new();
    let mut settled = false;
    let mut todo = vec![(set.clone(), Role::Mod, "you".to_owned())];
    while let Some((id, role, wanted_by)) = todo.pop() {
        if let Some(p) = found.get(&id) {
            check_role(&id, p, role, &wanted_by)?;
            continue;
        }
        let p = package(&id).with_context(|| format!("{id}, required by {wanted_by}"))?;
        check_role(&id, &p, role, &wanted_by)?;
        let requires = p.manifest.requires.keys().map(|dep| (dep, Role::Mod));
        let named = match &p.manifest.game {
            Some(Game::For(named)) if !settled => Some((named, Role::Game)),
            Some(Game::For(_) | Game::Is(_)) | None => None,
        };
        settled |= id == *set && named.is_some();
        todo.extend(
            requires
                .chain(named)
                .map(|(dep, role)| (dep.clone(), role, id.to_string())),
        );
        found.insert(id, p);
    }
    one_game(&found)?;
    Ok(found)
}

fn check_role(id: &PackageId, package: &Package, role: Role, wanted_by: &str) -> Result<()> {
    match (role, game_facts(&package.manifest)) {
        (Role::Mod, None) | (Role::Game, Some(_)) => Ok(()),
        (Role::Mod, Some(_)) => {
            bail!("{id} is a game, so {wanted_by} should name it as game, not as a mod")
        }
        (Role::Game, None) => bail!("{wanted_by} says {id} is its game, but it's a mod"),
    }
}

fn one_game(packages: &Packages) -> Result<()> {
    let mut games = packages
        .iter()
        .filter(|(_, p)| game_facts(&p.manifest).is_some())
        .map(|(id, _)| id);
    if let (Some(one), Some(other)) = (games.next(), games.next()) {
        bail!(
            "these mods are for different games: {one} and {other}; if that's the same game, \
             put game = and one of those in your set"
        );
    }
    Ok(())
}

/// What's known about the game, if any of them says which it is.
pub fn game(packages: &Packages) -> Option<(&PackageId, &GameFacts)> {
    let mut packages = packages.iter();
    packages.find_map(|(id, p)| Some((id, game_facts(&p.manifest)?)))
}

/// Those that no other here outranks. What a package says outranks what it requires says, however
/// many layers down, so a set of mods can settle what they disagree on.
pub fn outermost<'a, T>(
    packages: &Packages,
    said: Vec<(&'a PackageId, T)>,
) -> Vec<(&'a PackageId, T)> {
    let ids: Vec<&PackageId> = said.iter().map(|(id, _)| *id).collect();
    let outranked = |id: &PackageId| {
        ids.iter()
            .any(|by| needs(packages, by, id) && !needs(packages, id, by))
    };
    said.into_iter().filter(|(id, _)| !outranked(id)).collect()
}

/// Whether `id` requires `other`, or requires something that does.
fn needs(packages: &Packages, id: &PackageId, other: &PackageId) -> bool {
    let requires = |id: &PackageId| packages.get(id).map(|p| &p.manifest.requires);
    let mut seen = BTreeSet::new();
    let mut todo = vec![id];
    while let Some(next) = todo.pop() {
        for dep in requires(next).into_iter().flat_map(|deps| deps.keys()) {
            if dep == other {
                return true;
            }
            if seen.insert(dep) {
                todo.push(dep);
            }
        }
    }
    false
}

fn changes_anything(variant: &Variant) -> bool {
    !variant.files.is_empty() || !variant.patches.is_empty() || variant.launch.command.is_some()
}

/// Whether there are none, only the game or the player's sets with nothing in them.
pub fn no_mods(packages: &Packages) -> bool {
    packages.iter().all(|(id, package)| {
        let mut variants = package.manifest.platforms.values();
        let own = matches!(id, PackageId::Set(_));
        variants.all(|variant| own && !changes_anything(variant))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    fn fake(id: &PackageId) -> Result<Package> {
        let requires = match id.to_string().as_str() {
            "github:t/song" => "menu loader",
            "github:t/menu" => "loader",
            "github:t/mixed" => "menu",
            "github:t/unsettled" => "mixed menu",
            "github:t/ping" => "pong",
            "github:t/pong" => "ping",
            "github:t/loader" | "github:t/wrong" | "github:t/one" | "github:t/two" => "",
            other => bail!("no {other}"),
        };
        let mut text = match id.to_string().as_str() {
            "github:t/one" => "description = ''\ngame.steam = 1\n",
            "github:t/two" => "description = ''\ngame.steam = 2\n",
            "github:t/song" | "github:t/menu" => {
                "description = ''\ngame = 'github:t/one'\nplatform.any = {}\n"
            }
            "github:t/mixed" => "description = ''\ngame = 'github:t/two'\nplatform.any = {}\n",
            "github:t/wrong" => "description = ''\ngame = 'github:t/menu'\nplatform.any = {}\n",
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
        packages(&name.to_owned().try_into()?, fake)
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
    fn one_game_in_all() -> Result<()> {
        let steam = |name: &str| {
            let packages = resolve(name)?;
            anyhow::Ok(game(&packages).and_then(|(_, facts)| facts.steam.map(|app| app.0)))
        };
        assert_eq!(steam("github:t/song")?, Some(1));
        assert_eq!(steam("github:t/loader")?, None);
        assert_eq!(steam("github:t/mixed")?, Some(2), "the set's own word");
        assert!(steam("github:t/unsettled").is_err());
        assert!(steam("github:t/wrong").is_err(), "a mod as its game");
        assert!(steam("github:t/one").is_err(), "a game as a mod");
        Ok(())
    }
}
