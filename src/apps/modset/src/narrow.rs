//! Finds which change broke a set, by halving what's between versions that work and ones that don't.

use crate::lock::{self, Locked};
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Everything in a set, as in its lock.
pub type Versions = Vec<Locked>;

/// What the set was before one of its updates.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Before {
    pub number: u32,
    pub versions: Versions,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Search {
    /// The newest that's known to work, if any.
    pub works: Option<Versions>,
    /// The oldest that's known not to.
    pub broken: Versions,
    /// The last update that it still worked before.
    pub before: Option<u32>,
    /// Between those, the oldest first.
    pub between: Vec<Before>,
}

/// Something to play with.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Try {
    /// If it's from before an update.
    pub number: Option<u32>,
    pub versions: Versions,
}

/// What this needs from git and the player's set.
pub struct World<'a> {
    /// What a set comes to if it stays with these, or nothing if that's not possible.
    pub pick: &'a dyn Fn(&[Locked]) -> Result<Option<Versions>>,
    pub is_same: &'a dyn Fn(&Locked, &Locked) -> bool,
    /// The versions of a mod after one and before another, the oldest first.
    pub after: &'a dyn Fn(&Locked, &Locked) -> Result<Versions>,
}

pub fn answered(search: Search, tried: Try, works: bool) -> Search {
    let Search {
        works: worked,
        broken,
        before,
        mut between,
    } = search;
    if let Some(number) = tried.number {
        between.retain(|before| (before.number > number) == works && before.number != number);
    }
    if works {
        Search {
            works: Some(tried.versions),
            broken,
            before: tried.number.or(before),
            between,
        }
    } else {
        Search {
            works: worked,
            broken: tried.versions,
            before,
            between,
        }
    }
}

/// First which update it was, then which mod in it, and then which version of that. Nothing if that's as close as
/// it gets.
pub fn next(search: &Search, world: &World) -> Result<Option<Try>> {
    let before = search.between.iter().map(|before| {
        let versions = back_to(&before.versions, &search.broken);
        (Some(before.number), versions)
    });
    if let Some(found) = middle(before.collect(), search, world)? {
        return Ok(Some(found));
    }
    let Some(works) = &search.works else {
        return Ok(None);
    };
    let changed = changed(works, &search.broken, world);
    let some = (1..changed.len()).map(|n| {
        let some = changed.iter().take(n).map(|(_, new)| *new);
        (None, some.fold(works.clone(), |all, new| with(&all, new)))
    });
    if let Some(found) = middle(some.collect(), search, world)? {
        return Ok(Some(found));
    }
    for (old, new) in changed {
        // What only follows from another mod's version can't be changed by itself, so that's never anything new.
        let versions = (world.after)(old, new)?;
        let versions = versions
            .iter()
            .map(|version| (None, with(works, version)))
            .collect();
        if let Some(found) = middle(versions, search, world)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The mods that go from working to broken by themselves.
pub fn culprits<'a>(
    works: &'a [Locked],
    broken: &'a [Locked],
    world: &World,
) -> Result<Vec<&'a Locked>> {
    let mut culprits = Vec::new();
    for (old, new) in changed(works, broken, world) {
        let alone = (world.pick)(&with(works, new))?;
        if alone.is_some_and(|alone| !all_same(&alone, works, world)) {
            culprits.push(old);
        }
    }
    Ok(culprits)
}

/// The one halfway that isn't like what's known already, and can be tried at all.
fn middle(
    mut candidates: Vec<(Option<u32>, Versions)>,
    search: &Search,
    world: &World,
) -> Result<Option<Try>> {
    loop {
        let half = candidates.len() / 2;
        let Some((number, keep)) = candidates.get(half) else {
            return Ok(None);
        };
        let is_like = |versions: &[Locked], known: &[Locked]| all_same(versions, known, world);
        match (world.pick)(keep)? {
            None => {
                candidates.remove(half);
            }
            Some(versions) if is_like(&versions, &search.broken) => candidates.truncate(half),
            Some(versions) if search.works.iter().any(|works| is_like(&versions, works)) => {
                candidates.drain(..=half);
            }
            Some(versions) => {
                let number = *number;
                return Ok(Some(Try { number, versions }));
            }
        }
    }
}

/// Packages that are new since, or come from somewhere else now, stay as they are.
pub fn back_to(was: &[Locked], now: &[Locked]) -> Versions {
    let still = |old: &&Locked| lock::get(now, &old.name).is_none_or(|new| new.from == old.from);
    let old: Versions = was.iter().filter(still).cloned().collect();
    let new = now
        .iter()
        .filter(|new| lock::get(&old, &new.name).is_none())
        .cloned();
    old.iter().cloned().chain(new).collect()
}

fn with(all: &[Locked], one: &Locked) -> Versions {
    let others = all.iter().filter(|other| other.name != one.name);
    others.chain([one]).cloned().collect()
}

fn changed<'a>(
    works: &'a [Locked],
    broken: &'a [Locked],
    world: &World,
) -> Vec<(&'a Locked, &'a Locked)> {
    let both = works
        .iter()
        .filter_map(|old| Some((old, lock::get(broken, &old.name)?)));
    both.filter(|(old, new)| !(world.is_same)(old, new))
        .collect()
}

fn all_same(a: &[Locked], b: &[Locked], world: &World) -> bool {
    let is_there =
        |its: &Locked| lock::get(b, &its.name).is_some_and(|other| (world.is_same)(its, other));
    a.len() == b.len() && a.iter().all(is_there)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn locked(name: &str, version: u32) -> Result<Locked> {
        Ok(toml::from_str(&format!(
            "name = 'git+https://a/r#{name}'\ncommit = '{version:040}'"
        ))?)
    }

    fn all(versions: &[(&str, u32)]) -> Result<Versions> {
        versions.iter().map(|(n, v)| locked(n, *v)).collect()
    }

    fn version(all: &[Locked], name: &str) -> Result<u32> {
        let its = lock::get(all, &format!("git+https://a/r#{name}").try_into()?);
        its.map_or(Ok(0), |its| Ok(its.commit.to_string().parse()?))
    }

    #[test]
    fn only_what_the_update_changed() -> Result<()> {
        let was = all(&[("mod", 1), ("gone", 1), ("same", 1)])?;
        let now = all(&[("mod", 2), ("added", 1), ("same", 1)])?;
        let back = back_to(&was, &now);
        assert_eq!(
            back,
            all(&[("mod", 1), ("gone", 1), ("same", 1), ("added", 1)])?
        );
        Ok(())
    }

    /// Plays through it, with a loader whose version is always ten times that of mod `b`. Versions in `gone`
    /// can't be had.
    fn play(
        before: &[Versions],
        now: Versions,
        gone: &[u32],
        works: impl Fn(&[Locked]) -> Result<bool>,
    ) -> Result<(Search, Vec<Locked>, u32)> {
        let pick = |keep: &[Locked]| {
            let b = version(keep, "b")?;
            let picked = with(keep, &locked("loader", b.saturating_mul(10))?);
            Ok((!gone.contains(&b)).then_some(picked))
        };
        let after = |old: &Locked, new: &Locked| {
            let commit = |its: &Locked| its.commit.to_string().parse::<u32>();
            let between = commit(old)?.saturating_add(1)..commit(new)?;
            let one = |version| {
                let commit = format!("{version:040}").try_into()?;
                Ok(Locked {
                    commit,
                    ..old.clone()
                })
            };
            between.map(one).collect()
        };
        let world = World {
            pick: &pick,
            is_same: &|a, b| a == b,
            after: &after,
        };
        let between = (1..).zip(before.iter().cloned());
        let mut search = Search {
            works: None,
            broken: pick(&now)?.unwrap_or_default(),
            before: None,
            between: between
                .map(|(number, versions)| Before { number, versions })
                .collect(),
        };
        let tries = Cell::new(0_u32);
        while let Some(tried) = next(&search, &world)? {
            tries.set(tries.get().saturating_add(1));
            assert!(tries.get() < 30, "it goes on");
            let works = works(&tried.versions)?;
            search = answered(search, tried, works);
        }
        let good = search.works.clone().unwrap_or_default();
        let culprits = culprits(&good, &search.broken, &world)?;
        let culprits = culprits.into_iter().cloned().collect();
        Ok((search, culprits, tries.get()))
    }

    #[test]
    fn finds_the_version() -> Result<()> {
        let before = [
            all(&[("a", 1), ("b", 1), ("c", 1)])?,
            all(&[("a", 5), ("b", 1), ("c", 9)])?,
            all(&[("a", 30), ("b", 40), ("c", 9)])?,
        ];
        let now = || all(&[("a", 50), ("b", 41), ("c", 60)]);
        for first_broken in [2, 23, 40, 41] {
            let works = |all: &[Locked]| Ok(version(all, "b")? < first_broken);
            let (search, culprits, tries) = play(&before, now()?, &[], works)?;
            let good = search.works.unwrap_or_default();
            assert_eq!(version(&good, "b")?, first_broken - 1);
            assert_eq!(version(&search.broken, "b")?, first_broken);
            assert_eq!(culprits, [locked("b", first_broken - 1)?]);
            assert!(tries <= 10, "{tries}");
        }
        Ok(())
    }

    #[test]
    fn goes_around_what_is_gone() -> Result<()> {
        let before = [all(&[("a", 1), ("b", 1)])?, all(&[("a", 1), ("b", 7)])?];
        let works = |all: &[Locked]| Ok(version(all, "b")? < 6);
        let (search, ..) = play(&before, all(&[("a", 1), ("b", 9)])?, &[5, 7], works)?;
        assert_eq!(version(&search.works.unwrap_or_default(), "b")?, 4);
        assert_eq!(version(&search.broken, "b")?, 6);
        Ok(())
    }

    #[test]
    fn says_if_none_worked() -> Result<()> {
        let before = [all(&[("b", 1)])?, all(&[("b", 2)])?, all(&[("b", 3)])?];
        let (search, _, tries) = play(&before, all(&[("b", 4)])?, &[], |_| Ok(false))?;
        assert_eq!((search.works, tries), (None, 2));
        Ok(())
    }
}
