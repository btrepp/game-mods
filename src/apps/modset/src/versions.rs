//! Which version of each package a set comes to. The player's sets get the newest of what they list. What that
//! needs comes in the version it was made with, going by the `modset.lock` of whatever brings it in.

use crate::choice::Choices;
use crate::lock::{self, Locked};
use crate::manifest::{Fetched, Game};
use crate::package_id::{self, PackageId};
use crate::resolve::{self, Packages};
use crate::version::{self, Want};
use anyhow::{Result, bail};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// By address.
type Wants = BTreeMap<PackageId, Want>;

/// Mods that were made with different versions of another, neither of which has a say over the other.
#[derive(Debug)]
pub struct Clash<'a> {
    pub id: &'a PackageId,
    pub said: Vec<(&'a PackageId, &'a Locked)>,
    pub used: &'a Locked,
}

/// More than any real set needs.
const MAX_ROUNDS: usize = 20;

/// Another version can require others, so this goes on until what's there is what they all come to.
pub fn resolve(
    set: &PackageId,
    choices: &Choices,
    package: impl Fn(&PackageId, &Want) -> Result<Fetched>,
    has: impl Fn(&Locked, &Locked) -> bool,
) -> Result<Packages> {
    let off = |id: &PackageId| choices.get(id).is_some_and(|choice| choice.off);
    let mut settled = Wants::new();
    for _ in 0..MAX_ROUNDS {
        let used = RefCell::new(BTreeSet::new());
        // From the locks so far. What brings in something that has none can be in another's.
        let seen = RefCell::new(BTreeMap::new());
        let packages = resolve::packages(set, off, |id, said| {
            let said = match said {
                Want::Unsaid => seen.borrow().get(id).cloned().unwrap_or(Want::Unsaid),
                Want::Newest | Want::At(_) | Want::Locked(_) => said.clone(),
            };
            let settled = settled.get(id).cloned();
            let want = at(choices, id).or(settled).unwrap_or(said);
            let fetched = package(id, &want)?;
            for its in &fetched.package.lock {
                let want = || Want::Locked(Box::new(its.clone()));
                seen.borrow_mut()
                    .entry(its.name.clone())
                    .or_insert_with(want);
            }
            used.borrow_mut().insert((id.clone(), format!("{want:?}")));
            Ok(fetched)
        })?;
        let wants = settle(&packages, choices, &has).0;
        let used = used.into_inner();
        let is_right = |(id, used): &(PackageId, String)| {
            wants
                .get(id)
                .is_none_or(|want| format!("{want:?}") == *used)
        };
        if used.iter().all(is_right) {
            return Ok(packages);
        }
        settled = wants;
    }
    bail!("the versions that its mods were made with keep changing which others they need")
}

fn at(choices: &Choices, id: &PackageId) -> Option<Want> {
    let choice = choices.get(id)?;
    choice.at.as_ref().map(version::want)
}

/// `has` says whether the first version was made from the second.
pub fn settle<'a>(
    packages: &'a Packages,
    choices: &Choices,
    has: impl Fn(&Locked, &Locked) -> bool,
) -> (Wants, Vec<Clash<'a>>) {
    let (mut wants, mut clashes) = (Wants::new(), Vec::new());
    let ids: BTreeSet<&PackageId> = packages.keys().map(package_id::address).collect();
    for id in ids.into_iter().filter(|id| !is_set(id)) {
        if let Some(want) = at(choices, id) {
            wants.insert(id.clone(), want);
            continue;
        }
        if packages
            .keys()
            .any(|by| is_set(by) && brings(packages, by).contains(&id))
        {
            wants.insert(id.clone(), Want::Newest);
            continue;
        }
        let said = outermost(packages, id);
        let Some(used) = newest(said.iter().map(|(_, its)| *its), &has) else {
            wants.insert(id.clone(), Want::Unsaid);
            continue;
        };
        wants.insert(id.clone(), Want::Locked(Box::new(used.clone())));
        if said.iter().any(|(_, its)| *its != used) {
            clashes.push(Clash { id, said, used });
        }
    }
    (wants, clashes)
}

/// The one made from all the others. Where neither of two is made from the other, it's the later one.
fn newest<'a>(
    all: impl Iterator<Item = &'a Locked>,
    has: impl Fn(&Locked, &Locked) -> bool,
) -> Option<&'a Locked> {
    let date = |its: &Locked| (its.date.clone(), its.commit.to_string());
    let mut all: Vec<_> = all.collect();
    all.sort_by_key(|its| date(its)); // so that it doesn't matter who said it
    all.dedup();
    all.into_iter()
        .reduce(|old, new| if has(old, new) { old } else { new })
}

/// Those with it in their lock that aren't themselves brought in by another such.
fn outermost<'a>(packages: &'a Packages, id: &PackageId) -> Vec<(&'a PackageId, &'a Locked)> {
    let said: Vec<_> = packages
        .iter()
        .filter_map(|(by, package)| Some((by, lock::get(&package.lock, id)?)))
        .collect();
    let reach: BTreeMap<&PackageId, BTreeSet<&PackageId>> = said
        .iter()
        .map(|(by, _)| (*by, all_from(packages, by)))
        .collect();
    let has = |by: &PackageId, other: &PackageId| {
        let reach = reach.get(by);
        reach.is_some_and(|reach| reach.contains(package_id::address(other)))
    };
    let mut outer = said.clone();
    outer.retain(|(id, _)| !said.iter().any(|(by, _)| has(by, id) && !has(id, by)));
    outer
}

/// Everything that a package brings in, by address.
fn all_from<'a>(packages: &'a Packages, id: &'a PackageId) -> BTreeSet<&'a PackageId> {
    let (mut seen, mut todo) = (BTreeSet::new(), vec![id]);
    while let Some(next) = todo.pop() {
        for dep in brings(packages, next) {
            if seen.insert(dep) {
                todo.push(dep);
            }
        }
    }
    seen
}

/// What it names itself: what it requires, and its game.
fn brings<'a>(packages: &'a Packages, id: &PackageId) -> Vec<&'a PackageId> {
    let in_it = PackageId::GameIn(Box::new(id.clone()));
    let both = [packages.get(id), packages.get(&in_it)];
    let mut brings = Vec::new();
    for package in both.into_iter().flatten() {
        brings.extend(package.manifest.requires.keys());
        match &package.manifest.game {
            Some(Game::For(game)) => brings.push(game),
            Some(Game::Beside | Game::Is(_)) | None => {}
        }
    }
    brings
}

fn is_set(id: &PackageId) -> bool {
    matches!(id, PackageId::Set(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{self, File};
    use crate::git_object::ObjectId;
    use crate::manifest::{Origin, fetched};
    use anyhow::Context;

    /// By name and version: what it requires, and what's in its lock.
    type World<'a> = &'a [(&'a str, &'a str, &'a str)];

    fn id(name: &str) -> Result<PackageId> {
        match name {
            "set" => "set:set".to_owned().try_into(),
            name => format!("git+https://t/r#{name}").try_into(),
        }
    }

    fn entry(word: &str) -> Result<String> {
        let (name, version) = word.split_once('@').context("no version")?;
        Ok(format!(
            "[[package]]\nname = 'git+https://t/r#{name}'\ndate = '200{version}-01-01T00:00:00Z'\n\
             commit = '{version:0>40}'\n"
        ))
    }

    /// Which version of each it comes to, and what they clash on.
    fn picked(world: World, choices: &str) -> Result<String> {
        let used = RefCell::new(BTreeMap::new());
        let package = |its: &PackageId, want: &Want| {
            let of = |commit: &ObjectId| commit.to_string().trim_start_matches('0').to_owned();
            let version = match want {
                Want::Newest => "9".to_owned(),
                Want::At(commit) => of(commit),
                Want::Locked(locked) => of(&locked.commit),
                Want::Unsaid => bail!("unsaid"),
            };
            let name = its
                .to_string()
                .replace("git+https://t/r#", "")
                .replace("set:", "");
            let found = world.iter().find(|(n, v, _)| *n == name && *v == version);
            let (.., has) = found.with_context(|| format!("no {name} {version}"))?;
            used.borrow_mut().insert(its.clone(), version);
            let (requires, locks) = has.split_once('|').unwrap_or((has, ""));
            let mut text = "description = ''\n".to_owned();
            for name in requires.split_whitespace() {
                text.push_str(&format!("requires.{name} = 'git+https://t/r#{name}'\n"));
            }
            let lock: Result<String> = locks.split_whitespace().map(entry).collect();
            let files = [
                (File::Mod, text.into_bytes()),
                (File::Lock, lock?.into_bytes()),
            ];
            Ok(fetched(definition::read(&files)?, Origin::Local("".into())))
        };
        let choices = toml::from_str(choices)?;
        let packages = resolve(&id("set")?, &choices, package, |_, _| false)?;
        let used = used.into_inner();
        let mut all = Vec::new();
        for its in packages.keys().filter(|its| !is_set(its)) {
            let version = used.get(its).context("not used")?;
            all.push(format!("{its}@{version}").replace("git+https://t/r#", ""));
        }
        let clashes = settle(&packages, &choices, |_, _| false).1;
        all.extend(clashes.iter().map(|clash| format!("!{}", clash.id)));
        Ok(all.join(" ").replace("git+https://t/r#", ""))
    }

    const LOADER: World = &[
        ("l", "9", ""),
        ("l", "1", "old|old@3"),
        ("l", "2", ""),
        ("old", "3", ""),
    ];

    fn with(rest: World, choices: &str) -> Result<String> {
        picked(&[LOADER, rest].concat(), choices)
    }

    #[test]
    fn a_set_gets_the_newest_and_that_brings_its_own() -> Result<()> {
        assert_eq!(with(&[("set", "9", "l")], "")?, "l@9");
        let a = ("a", "9", "l|l@1 old@3");
        assert_eq!(with(&[("set", "9", "a"), a], "")?, "a@9 l@1 old@3");
        for order in ["a l", "l a"] {
            assert_eq!(with(&[("set", "9", order), a], "")?, "a@9 l@9", "{order}");
        }
        let unsaid = with(&[("set", "9", "b"), ("b", "9", "l")], "");
        assert!(unsaid.is_err(), "b has no lock");
        let (p, b) = (("p", "9", "b|b@9 l@2"), ("b", "9", "l"));
        assert_eq!(with(&[("set", "9", "p"), p, b], "")?, "b@9 l@2 p@9");
        Ok(())
    }

    #[test]
    fn the_player_has_the_last_word() -> Result<()> {
        let world = [("set", "9", "a"), ("a", "9", "l|l@1 old@3")];
        assert_eq!(
            with(&world, "'git+https://t/r#l'.at = 'newest'")?,
            "a@9 l@9"
        );
        let two = format!("'git+https://t/r#l'.at = '{:0>40}'", 2);
        assert_eq!(with(&world, &two)?, "a@9 l@2");
        Ok(())
    }

    #[test]
    fn the_newer_one_if_they_clash() -> Result<()> {
        let (a, b) = (("a", "9", "l|l@1 old@3"), ("b", "9", "l|l@2"));
        let two = with(&[("set", "9", "a b"), a, b], "")?;
        assert_eq!(two, "a@9 b@9 l@2 !l");
        // A pack that has both settles it.
        let pack = ("p", "9", "a b|a@9 b@9 l@1 old@3");
        let world = [("set", "9", "p"), pack, a, b];
        assert_eq!(with(&world, "")?, "a@9 b@9 l@1 old@3 p@9");
        Ok(())
    }

    #[test]
    fn git_goes_over_dates() -> Result<()> {
        let locked = |version: &str| -> Result<Locked> {
            let lock: lock::Lock = toml::from_str(&entry(&format!("l@{version}"))?)?;
            lock.packages.into_iter().next().context("nothing")
        };
        let (a, b, c) = (locked("1")?, locked("2")?, locked("3")?);
        let all = || [&c, &a, &b].into_iter();
        assert_eq!(newest(all(), |_, _| false), Some(&c));
        // 2 was made from 3, on a computer with the wrong time.
        let has = |new: &Locked, old: &Locked| (new, old) == (&b, &c);
        assert_eq!(newest(all(), has), Some(&b));
        Ok(())
    }

    #[test]
    fn stops_going_round() {
        // Which l there is depends on b, which only comes with one of them.
        let world: World = &[
            ("set", "9", "a"),
            ("a", "9", "l|l@1"),
            ("l", "1", "b|b@3"),
            ("l", "2", ""),
            ("b", "3", "l|l@2"),
        ];
        // b requires l back, so neither is further out than the other, but a is.
        assert!(picked(world, "").is_ok());
        let world: World = &[
            ("set", "9", "a c"),
            ("a", "9", "l|l@1"),
            ("c", "9", ""),
            ("l", "1", "b|b@3"),
            ("l", "2", ""),
            ("b", "3", "d|d@4"),
            ("d", "4", "l|l@2"),
        ];
        assert!(picked(world, "").is_ok());
    }
}
