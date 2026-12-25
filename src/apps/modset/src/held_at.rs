//! Which packages stay at one version. Whatever requires one can say, and the outermost decides, as with
//! folders and settings.

use crate::manifest::Fetched;
use crate::package_id::PackageId;
use crate::resolve::{self, Packages};
use crate::version::Version;
use anyhow::{Result, bail};
use std::cell::RefCell;
use std::collections::BTreeMap;

pub type Held = BTreeMap<PackageId, Version>;

/// More than any real set needs. Two versions that each want the other would go on forever.
const MAX_ROUNDS: usize = 20;

pub fn settle(packages: &Packages) -> Result<Held> {
    let mut held = Held::new();
    for id in packages.keys() {
        let said = packages
            .iter()
            .filter_map(|(by, package)| Some((by, package.manifest.versions.get(id)?)))
            .collect();
        let mut found: Option<(&PackageId, &Version)> = None;
        for (by, version) in resolve::outermost(packages, said) {
            match found {
                Some((other, its)) if its != version => bail!(
                    "{other} needs {id} at {its}, and {by} needs it at {version}. Say which in your set, with at = \"…\""
                ),
                Some(_) | None => found = Some((by, version)),
            }
        }
        held.extend(found.map(|(_, version)| (id.clone(), version.clone())));
    }
    Ok(held)
}

/// Another version can require others, so this goes on until what's there is what they all ask for.
pub fn resolve(
    set: &PackageId,
    off: impl Fn(&PackageId) -> bool,
    package: impl Fn(&PackageId, Option<&Version>) -> Result<Fetched>,
) -> Result<Packages> {
    let mut held = Held::new();
    for _ in 0..MAX_ROUNDS {
        let used = RefCell::new(Held::new());
        let packages = resolve::packages(set, &off, |id, said| {
            let at = held.get(id).or(said);
            if let Some(at) = at {
                used.borrow_mut().insert(id.clone(), at.clone());
            }
            package(id, at)
        })?;
        let wanted = settle(&packages)?;
        if used.into_inner() == wanted {
            return Ok(packages);
        }
        held = wanted;
    }
    bail!("the versions that its mods stay with keep changing which others they need")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{self, File};
    use crate::manifest::{Origin, fetched};
    use anyhow::Context;

    /// By name and version, what it requires.
    type World<'a> = &'a [(&'a str, &'a str, &'a str)];

    /// Which version of each it comes to.
    fn picked(world: World) -> Result<String> {
        let used = RefCell::new(BTreeMap::new());
        let package = |id: &PackageId, at: Option<&Version>| {
            let name = id.to_string().replace("github:t/", "");
            let at = at.map_or("new".to_owned(), ToString::to_string);
            let found = world.iter().find(|(n, v, _)| *n == name && *v == at);
            let (.., requires) = found.with_context(|| format!("no {name} {at}"))?;
            used.borrow_mut().insert(name, at);
            let mut text = "description = ''\n".to_owned();
            for word in requires.split_whitespace() {
                let (name, at) = word.split_once('@').unwrap_or((word, ""));
                text.push_str(&match at {
                    "" => format!("requires.{name} = 'github:t/{name}'\n"),
                    at => format!("requires.{name} = {{ mod = 'github:t/{name}', at = '{at}' }}\n"),
                });
            }
            let files = [(File::Mod, text.into_bytes())];
            Ok(fetched(definition::read(&files)?, Origin::Local("".into())))
        };
        let set = "github:t/set".to_owned().try_into()?;
        let packages = resolve(&set, |_| false, package)?;
        let used = used.into_inner();
        let names = packages
            .keys()
            .map(|id| id.to_string().replace("github:t/", ""));
        let versions = names.filter(|name| name != "set").map(|name| {
            let at = used.get(&name).cloned().unwrap_or_default();
            format!("{name}@{at}")
        });
        Ok(versions.collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn the_outermost_decides() -> Result<()> {
        let loader = [
            ("l", "new", ""),
            ("l", "1", "old"),
            ("l", "2", ""),
            ("old", "new", ""),
        ];
        let with = |rest: World| picked(&[&loader, rest].concat());
        assert_eq!(with(&[("set", "new", "l")])?, "l@new");
        assert_eq!(with(&[("set", "new", "l@2")])?, "l@2");
        assert_eq!(
            with(&[("set", "new", "l@1")])?,
            "l@1 old@new",
            "with what that needs"
        );
        // It doesn't matter who's looked at first.
        for order in ["a l", "l a"] {
            let set = ("set", "new", order);
            assert_eq!(with(&[set, ("a", "new", "l@2")])?, "a@new l@2");
        }
        assert_eq!(
            with(&[("set", "new", "a l@2"), ("a", "new", "l@1")])?,
            "a@new l@2"
        );
        let two = [("a", "new", "l@1"), ("b", "new", "l@2")];
        assert!(with(&[&[("set", "new", "a b")], two.as_slice()].concat()).is_err());
        assert_eq!(
            with(&[&[("set", "new", "a b l@2")], two.as_slice()].concat())?,
            "a@new b@new l@2"
        );
        Ok(())
    }

    #[test]
    fn an_old_one_can_hold_others_or_not() -> Result<()> {
        let world = [
            ("set", "new", "b a"),
            ("b", "new", "a@1"),
            ("a", "new", "c@9"),
            ("a", "1", "c"),
            ("c", "new", ""),
            ("c", "9", ""),
        ];
        assert_eq!(picked(&world)?, "a@1 b@new c@new");
        Ok(())
    }

    #[test]
    fn stops_going_round() {
        // With b at 1, nothing holds a, and the new a holds b at 2, which holds a.
        let world = [
            ("set", "new", "a b"),
            ("a", "new", "b@2"),
            ("a", "1", ""),
            ("b", "new", ""),
            ("b", "2", "a@1"),
        ];
        assert!(picked(&world).is_err());
    }
}
