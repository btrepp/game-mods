//! Turns a game's list of mods into the exact packages it gets.
//!
//! One version of each package per game, since they share a folder: the locked one if it
//! still suits, else the newest that suits everything that needs it. There's no
//! backtracking: if that newest set doesn't fit together, it's an error.

use crate::game_id::GameId;
use crate::lock::{self, Lock, Locked};
use crate::manifest::{Origin, Package};
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use semver::VersionReq;
use std::collections::BTreeMap;

pub type Packages = BTreeMap<PackageId, Package>;
type Wanted = BTreeMap<PackageId, VersionReq>;

/// Who needs a package, and which versions will do.
type Needs = BTreeMap<PackageId, Vec<(String, VersionReq)>>;

const MAX_ROUNDS: usize = 100;

/// Picks versions, looks at what those need, and repeats until nothing changes.
pub fn packages(
    game: &GameId,
    list: &Wanted,
    lock: &Lock,
    versions: impl Fn(&PackageId) -> Result<Vec<Package>>,
) -> Result<Packages> {
    let mut packages = Packages::new();
    for _ in 0..MAX_ROUNDS {
        let mut next = Packages::new();
        for (id, need) in needs(list, &packages) {
            let package = pick(&id, &need, versions(&id)?, lock::get(lock, &id))?;
            next.insert(id, package);
        }
        if same(&packages, &next) {
            check_game(game, &next)?;
            return Ok(next);
        }
        packages = next;
    }
    bail!("couldn't settle on versions that fit together")
}

/// What the list and everything reachable from it need, given the versions picked so far.
fn needs(list: &Wanted, packages: &Packages) -> Needs {
    let mut needs = Needs::new();
    let mut todo: Vec<(&PackageId, &VersionReq, String)> = list
        .iter()
        .map(|(id, version)| (id, version, "your list".to_owned()))
        .collect();
    while let Some((id, version, by)) = todo.pop() {
        let first_visit = !needs.contains_key(id);
        needs
            .entry(id.clone())
            .or_default()
            .push((by, version.clone()));
        if let Some(package) = packages.get(id).filter(|_| first_visit) {
            let by = format!("{id} {}", package.manifest.package.version);
            todo.extend(
                package
                    .manifest
                    .dependencies
                    .iter()
                    .map(|(id, version)| (id, version, by.clone())),
            );
        }
    }
    needs
}

fn pick(
    id: &PackageId,
    needs: &[(String, VersionReq)],
    candidates: Vec<Package>,
    locked: Option<&Locked>,
) -> Result<Package> {
    let suits = |v: &semver::Version| needs.iter().all(|(_, need)| need.matches(v));
    let patched = candidates
        .iter()
        .any(|p| matches!(p.origin, Origin::Local(_)));
    if let Some(locked) = locked.filter(|l| suits(&l.version) && !patched) {
        return pick_locked(locked, candidates);
    }
    let have: Vec<String> = candidates
        .iter()
        .map(|p| p.manifest.package.version.to_string())
        .collect();
    let suitable = candidates
        .into_iter()
        .filter(|p| suits(&p.manifest.package.version));
    let newest =
        suitable.max_by(|a, b| a.manifest.package.version.cmp(&b.manifest.package.version));
    newest.with_context(|| no_version(id, needs, &have))
}

fn pick_locked(locked: &Locked, candidates: Vec<Package>) -> Result<Package> {
    let Locked {
        name,
        version,
        checksum,
        ..
    } = locked;
    let found = candidates
        .into_iter()
        .find(|p| p.manifest.package.version == *version);
    match found {
        Some(p) if matches!(&p.origin, Origin::Index(now) if now == checksum) => Ok(p),
        Some(_) => bail!(
            "{name} {version} in the index has changed since it was locked; run `modset update` if that's expected"
        ),
        None => bail!("{name} {version} is locked but no longer in the index; run `modset update`"),
    }
}

fn no_version(id: &PackageId, needs: &[(String, VersionReq)], have: &[String]) -> String {
    let needs: Vec<String> = needs
        .iter()
        .map(|(by, need)| format!("{by} needs {need}"))
        .collect();
    let have = if have.is_empty() {
        "it isn't in the index".to_owned()
    } else {
        format!("there is {}", have.join(", "))
    };
    format!("no version of {id} fits: {}; {have}", needs.join(", "))
}

fn same(a: &Packages, b: &Packages) -> bool {
    let versions = |p: &Packages| -> Vec<_> {
        p.iter()
            .map(|(id, p)| (id.clone(), p.manifest.package.version.clone()))
            .collect()
    };
    versions(a) == versions(b)
}

fn check_game(game: &GameId, packages: &Packages) -> Result<()> {
    for (id, package) in packages {
        if let Some(other) = package
            .manifest
            .package
            .game
            .as_ref()
            .filter(|other| *other != game)
        {
            bail!("{id} is for {other}, not {game}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest;

    const INDEX: &[(&str, &str, &str, &str)] = &[
        ("t/loader", "1.0.0", "", ""),
        ("t/loader", "1.2.0", "", ""),
        ("t/loader", "2.0.0", "", ""),
        ("t/menu", "1.0.0", "one", "'t/loader' = '1'"),
        (
            "t/song",
            "0.1.0",
            "one",
            "'t/menu' = '1'\n't/loader' = '1.0'",
        ),
        ("t/new", "1.0.0", "one", "'t/loader' = '2'"),
        ("t/other-game", "1.0.0", "two", "'t/loader' = '2'"),
        ("t/mixed", "1.0.0", "two", "'t/menu' = '1'"),
        ("t/ping", "1.0.0", "one", "'t/pong' = '1'"),
        ("t/pong", "1.0.0", "one", "'t/ping' = '1'"),
    ];

    fn versions(id: &PackageId) -> Result<Vec<Package>> {
        let rows = INDEX.iter().filter(|(name, ..)| *name == id.to_string());
        rows.map(|(name, version, game, needs)| {
            let game = if game.is_empty() { String::new() } else { format!("game='{game}'\n") };
            let text = format!("[package]\nname='{name}'\nversion='{version}'\ndescription=''\n{game}[dependencies]\n{needs}");
            Ok(Package { origin: Origin::Index(digest::of(text.as_bytes())), manifest: toml::from_str(&text)? })
        })
        .collect()
    }

    fn resolve(mods: &[(&str, &str)], lock: &Lock) -> Result<Packages> {
        let wanted = |(id, version): &(&str, &str)| {
            Ok((PackageId::try_from((*id).to_owned())?, version.parse()?))
        };
        let list = mods.iter().map(wanted).collect::<Result<_>>()?;
        packages(&GameId::try_from("one".to_owned())?, &list, lock, versions)
    }

    fn names(mods: &[(&str, &str)], lock: &Lock) -> Result<String> {
        let packages = resolve(mods, lock)?;
        let names = packages
            .iter()
            .map(|(id, p)| format!("{id}@{}", p.manifest.package.version));
        Ok(names.collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn newest_version_that_suits_everyone() -> Result<()> {
        let none = Lock::default();
        assert_eq!(
            names(&[("t/song", "0.1")], &none)?,
            "t/loader@1.2.0 t/menu@1.0.0 t/song@0.1.0"
        );
        assert_eq!(names(&[("t/loader", "*")], &none)?, "t/loader@2.0.0");
        assert_eq!(
            names(&[("t/loader", "*"), ("t/menu", "1")], &none)?,
            "t/loader@1.2.0 t/menu@1.0.0"
        );
        assert_eq!(
            names(&[("t/pong", "1")], &none)?,
            "t/ping@1.0.0 t/pong@1.0.0"
        );
        assert_eq!(names(&[], &none)?, "");
        Ok(())
    }

    #[test]
    fn refuses_what_cannot_fit() {
        let fails = |mods: &[(&str, &str)]| resolve(mods, &Lock::default()).is_err();
        assert!(
            fails(&[("t/menu", "1"), ("t/new", "1")]),
            "two loader versions"
        );
        assert!(fails(&[("t/other-game", "1")]), "a mod for another game");
        assert!(fails(&[("t/menu", "3")]), "no such version");
        assert!(fails(&[("t/missing", "1")]));
    }

    #[test]
    fn keeps_locked_versions_while_they_suit() -> Result<()> {
        let mut lock = lock::of(&resolve(
            &[("t/loader", "=1.0.0"), ("t/menu", "1")],
            &Lock::default(),
        )?);
        assert_eq!(
            names(&[("t/menu", "1")], &lock)?,
            "t/loader@1.0.0 t/menu@1.0.0"
        );
        assert_eq!(
            names(&[("t/new", "1")], &lock)?,
            "t/loader@2.0.0 t/new@1.0.0",
            "no longer suits"
        );
        for p in &mut lock.packages {
            p.checksum = digest::of(b"tampered");
        }
        assert!(resolve(&[("t/menu", "1")], &lock).is_err());
        Ok(())
    }
}
