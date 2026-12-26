//! A list of mods plus everything they require.

use crate::lock;
use crate::manifest::{Fetched, Game, GameFacts, Package, Variant, game_facts};
use crate::package_id::{self, PackageId};
use crate::version::Want;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// By name, so a game gets one of each and mods share it.
pub type Packages = BTreeMap<PackageId, Package>;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Mod,
    Game,
}

/// Still to look at.
struct Wanted {
    id: PackageId,
    role: Role,
    want: Want,
    by: String,
}

/// The applied set, and everything it brings in. If it names a game, that goes over what its mods
/// say. `package` also gets the version that whatever led to it wants, and others may want another. What's `off` stays out, with what only that requires. Loops are fine: order doesn't matter, because who requires whom settles whose file is used.
pub fn packages(
    set: &PackageId,
    off: impl Fn(&PackageId) -> bool,
    package: impl Fn(&PackageId, &Want) -> Result<Fetched>,
) -> Result<Packages> {
    let mut found = Packages::new();
    let mut settled = false;
    let mut todo = vec![Wanted {
        id: set.clone(),
        role: Role::Mod,
        want: Want::Newest,
        by: "you".to_owned(),
    }];
    while let Some(Wanted {
        id,
        role,
        want,
        by: wanted_by,
    }) = todo.pop()
    {
        if id != *set && off(&id) {
            if role == Role::Game {
                bail!("your set says {id} is off, but that's the game");
            }
            continue;
        }
        let bundled = PackageId::GameIn(Box::new(id.clone()));
        if role == Role::Game && found.contains_key(&bundled) {
            continue;
        }
        if let Some(p) = found.get(&id) {
            check_role(&id, p, role, &wanted_by)?;
            continue;
        }
        let Fetched { package: p, game } =
            package(&id, &want).with_context(|| format!("{id}, required by {wanted_by}"))?;
        match (role, game) {
            // Only the game is wanted, not the mod that it's with.
            (Role::Game, Some(game)) => {
                todo.extend(requires(&game, &bundled));
                found.insert(bundled, game);
                continue;
            }
            (Role::Mod, Some(game)) if !settled => {
                todo.extend(requires(&game, &bundled));
                found.insert(bundled, game);
            }
            (Role::Mod | Role::Game, _) => {}
        }
        check_role(&id, &p, role, &wanted_by)?;
        let named = match &p.manifest.game {
            Some(Game::For(named)) if !settled => Some((named, Role::Game)),
            Some(Game::For(_) | Game::Beside | Game::Is(_)) | None => None,
        };
        settled |= id == *set && named.is_some();
        todo.extend(requires(&p, &id));
        todo.extend(named.map(|(dep, role)| Wanted {
            id: dep.clone(),
            role,
            want: said(&p, &id, dep),
            by: id.to_string(),
        }));
        found.insert(id, p);
    }
    one_game(&found)?;
    Ok(found)
}

fn requires(package: &Package, by: &PackageId) -> Vec<Wanted> {
    let requires = package.manifest.requires.keys();
    requires
        .map(|dep| Wanted {
            id: dep.clone(),
            role: Role::Mod,
            want: said(package, by, dep),
            by: by.to_string(),
        })
        .collect()
}

/// Which version of `dep` a package asks for. The player's own sets are for the newest.
fn said(package: &Package, id: &PackageId, dep: &PackageId) -> Want {
    match lock::get(&package.lock, dep) {
        _ if matches!(id, PackageId::Set(_)) => Want::Newest,
        Some(locked) => Want::Locked(Box::new(locked.clone())),
        None => Want::Unsaid,
    }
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

/// Mods that name another package as their game than the one that's used. It can be the same game.
pub fn for_others(packages: &Packages) -> Vec<(&PackageId, &PackageId)> {
    let Some((used, _)) = game(packages) else {
        return Vec::new();
    };
    let named = packages.iter().filter_map(|(id, package)| {
        let named = match package.manifest.game.as_ref()? {
            Game::For(named) => named,
            Game::Beside => id,
            Game::Is(_) => return None,
        };
        Some((id, named))
    });
    named
        .filter(|(_, named)| *named != package_id::address(used))
        .collect()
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
    let outranked = |id: &PackageId| ids.iter().any(|by| outranks(packages, by, id));
    said.into_iter().filter(|(id, _)| !outranked(id)).collect()
}

/// Whether what `id` says goes over what `other` says, as it requires that. Not if they require each other.
pub fn outranks(packages: &Packages, id: &PackageId, other: &PackageId) -> bool {
    needs(packages, id, other) && !needs(packages, other, id)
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
    !variant.files.is_empty() || !variant.edits.is_empty() || variant.launch.command.is_some()
}

/// Whether there are none, only the game or the player's sets with nothing in them.
pub fn no_mods(packages: &Packages) -> bool {
    packages.iter().all(|(id, package)| {
        let mut variants = package.manifest.platforms.values();
        let own = matches!(id, PackageId::Set(_));
        // A tool does nothing by itself.
        package.manifest.tool.is_some() || variants.all(|variant| own && !changes_anything(variant))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{self, File};
    use crate::manifest::{Origin, fetched};

    fn fake(id: &PackageId, _: &Want) -> Result<Fetched> {
        let requires = match id.to_string().as_str() {
            "git+https://t/r#song" => "menu loader",
            "git+https://t/r#menu" => "loader",
            "git+https://t/r#mixed" => "menu",
            "git+https://t/r#unsettled" => "mixed menu",
            "git+https://t/r#ping" => "pong",
            "git+https://t/r#pong" => "ping",
            "git+https://t/r#uses" => "both",
            "git+https://t/r#loader"
            | "git+https://t/r#both"
            | "git+https://t/r#beside"
            | "git+https://t/r#wrong"
            | "git+https://t/r#one"
            | "git+https://t/r#two" => "",
            other => bail!("no {other}"),
        };
        let mut text = match id.to_string().as_str() {
            "git+https://t/r#one" => "description = ''\nsteam = 1\n",
            "git+https://t/r#two" => "description = ''\nsteam = 2\n",
            "git+https://t/r#song" | "git+https://t/r#menu" => {
                "description = ''\ngame = 'git+https://t/r#one'\nplatform.any = {}\n"
            }
            "git+https://t/r#mixed" => {
                "description = ''\ngame = 'git+https://t/r#two'\nplatform.any = {}\n"
            }
            "git+https://t/r#beside" => "description = ''\ngame = 'git+https://t/r#both'\n",
            "git+https://t/r#both" => "description = ''\ngame = './game.toml'\n",
            "git+https://t/r#wrong" => {
                "description = ''\ngame = 'git+https://t/r#menu'\nplatform.any = {}\n"
            }
            _ => "description = ''\nplatform.any = {}\n",
        }
        .to_owned();
        for name in requires.split_whitespace() {
            text.push_str(&format!("requires.{name} = 'git+https://t/r#{name}'\n"));
        }
        let game = |text: &str| (File::Game, text.as_bytes().to_vec());
        let files = match id.to_string().as_str() {
            "git+https://t/r#one" | "git+https://t/r#two" => vec![game(&text)],
            "git+https://t/r#both" => {
                vec![(File::Mod, text.into_bytes()), game("description = 'g'")]
            }
            _ => vec![(File::Mod, text.into_bytes())],
        };
        Ok(fetched(definition::read(&files)?, Origin::Local("".into())))
    }

    fn resolve(name: &str) -> Result<Packages> {
        packages(&name.to_owned().try_into()?, |_| false, fake)
    }

    #[test]
    fn follows_mods_that_need_mods_once() -> Result<()> {
        let names = |p: &Packages| p.keys().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            names(&resolve("git+https://t/r#song")?),
            [
                "git+https://t/r#loader",
                "git+https://t/r#menu",
                "git+https://t/r#one",
                "git+https://t/r#song"
            ]
        );
        assert_eq!(
            names(&resolve("git+https://t/r#ping")?),
            ["git+https://t/r#ping", "git+https://t/r#pong"]
        );
        assert!(resolve("git+https://t/r#missing").is_err());
        Ok(())
    }

    #[test]
    fn leaves_out_whats_off() -> Result<()> {
        let without = |off: &str| -> Result<Vec<String>> {
            let song = "git+https://t/r#song".to_owned().try_into()?;
            let found = packages(&song, |id| id.to_string() == off, fake)?;
            Ok(found.keys().map(ToString::to_string).collect())
        };
        assert_eq!(
            without("git+https://t/r#menu")?,
            [
                "git+https://t/r#loader",
                "git+https://t/r#one",
                "git+https://t/r#song"
            ]
        );
        assert_eq!(
            without("git+https://t/r#loader")?,
            [
                "git+https://t/r#menu",
                "git+https://t/r#one",
                "git+https://t/r#song"
            ]
        );
        assert_eq!(
            without("git+https://t/r#song")?.len(),
            4,
            "it's what's applied"
        );
        assert!(without("git+https://t/r#one").is_err(), "the game");
        Ok(())
    }

    #[test]
    fn one_game_in_all() -> Result<()> {
        let steam = |name: &str| {
            let packages = resolve(name)?;
            anyhow::Ok(game(&packages).and_then(|(_, facts)| facts.steam.map(|app| app.0)))
        };
        assert_eq!(steam("git+https://t/r#song")?, Some(1));
        assert_eq!(steam("git+https://t/r#loader")?, None);
        assert_eq!(
            steam("git+https://t/r#mixed")?,
            Some(2),
            "the set's own word"
        );
        let others = |name: &str| -> Result<Vec<(String, String)>> {
            let packages = resolve(name)?;
            let others = for_others(&packages);
            let text = |(id, named): (&PackageId, &PackageId)| (id.to_string(), named.to_string());
            Ok(others.into_iter().map(text).collect())
        };
        assert!(others("git+https://t/r#song")?.is_empty());
        let menu = (
            "git+https://t/r#menu".to_owned(),
            "git+https://t/r#one".to_owned(),
        );
        assert_eq!(
            others("git+https://t/r#mixed")?,
            [menu],
            "said, as it may be a mistake"
        );
        assert!(steam("git+https://t/r#unsettled").is_err());
        assert!(steam("git+https://t/r#wrong").is_err(), "a mod as its game");
        assert!(steam("git+https://t/r#one").is_err(), "a game as a mod");
        Ok(())
    }

    #[test]
    fn a_game_can_come_with_a_mod() -> Result<()> {
        let ids = |name| -> Result<Vec<String>> {
            Ok(resolve(name)?.keys().map(ToString::to_string).collect())
        };
        let (both, game) = ("git+https://t/r#both", "git+https://t/r#both (its game)");
        assert_eq!(ids(both)?, [both, game]);
        assert_eq!(
            ids("git+https://t/r#uses")?,
            [both, "git+https://t/r#uses", game]
        );
        // Another mod for that game doesn't bring in the mod.
        assert_eq!(
            ids("git+https://t/r#beside")?,
            ["git+https://t/r#beside", game]
        );
        Ok(())
    }
}
