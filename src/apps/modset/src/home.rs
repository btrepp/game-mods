//! Which folder each package's paths start in. That's the game's own, unless something that requires the
//! package says `in`. So a loader needn't know any game, and whatever joins the two says where it goes.

use crate::dest::{self, Dest};
use crate::package_id::PackageId;
use crate::rel_path::{RelPath, fold, relocate};
use crate::resolve::{self, Packages};
use crate::takes;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// Only those that aren't in the game's own folder.
#[derive(Debug, Default)]
pub struct Homes(BTreeMap<PackageId, RelPath>);

pub fn find(packages: &Packages) -> Result<Homes> {
    let mut homes = Homes::default();
    for (id, package) in packages {
        match (home(packages, id, &[])?, &package.manifest.place) {
            (Some(home), _) => {
                homes.0.insert(id.clone(), home);
            }
            (None, Some(place)) => bail!(
                "{id} has to be told where to go. Whatever requires it has to say, with in: {}. \
                 There may be a mod that does that for your game",
                takes::in_words(place)
            ),
            (None, None) => {}
        }
    }
    Ok(homes)
}

/// Where a path of that package's goes.
pub fn resolve(homes: &Homes, id: &PackageId, path: &RelPath) -> Result<Dest> {
    let top = RelPath::folder();
    let home = homes.0.get(id).unwrap_or(&top);
    dest::resolve(path, home).with_context(|| format!("package {id}"))
}

/// What the outermost that say anything say. That's from their own folder. `inner` are those that this is for.
fn home(packages: &Packages, id: &PackageId, inner: &[&PackageId]) -> Result<Option<RelPath>> {
    if inner.contains(&id) {
        bail!("{id} is in its own folder, going by what requires what");
    }
    let said = packages
        .iter()
        .filter_map(|(by, package)| Some((by, package.manifest.places.get(id)?)))
        .collect();
    let inner = &[inner, &[id]].concat();
    let mut found: Option<(&PackageId, RelPath)> = None;
    for (by, place) in resolve::outermost(packages, said) {
        let parent = home(packages, by, inner)?.unwrap_or_else(RelPath::folder);
        let place = relocate(place, &RelPath::folder(), &parent).context("not a folder")?;
        match &found {
            Some((other, there)) if fold(there.as_str()) != fold(place.as_str()) => bail!(
                "{other} has {id} in {there}, and {by} has it in {place}. Say which in your set, with in = \"…\""
            ),
            Some(_) => {}
            None => found = Some((by, place)),
        }
    }
    Ok(found.map(|(_, place)| place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Origin, Package};

    /// Where `a.dll` of the first one goes. They're called p0, p1 and so on.
    fn place(texts: &[&str]) -> Result<String> {
        let mut packages = Packages::new();
        for (i, text) in texts.iter().enumerate() {
            let package = Package {
                origin: Origin::Local("".into()),
                manifest: toml::from_str(&format!("description = ''\n{text}"))?,
            };
            packages.insert(format!("github:t/p{i}").try_into()?, package);
        }
        let id = "github:t/p0".to_owned().try_into()?;
        let path = "a.dll".to_owned().try_into()?;
        Ok(resolve(&find(&packages)?, &id, &path)?.to_string())
    }

    fn requires(i: usize, place: &str) -> String {
        format!("requires.p{i} = {{ mod = 'github:t/p{i}', in = '{place}' }}\n")
    }

    #[test]
    fn goes_where_it_is_told() -> Result<()> {
        let (x, y) = (requires(0, "X"), requires(0, "Y"));
        let plain = "requires.p0 = 'github:t/p0'";
        assert_eq!(place(&[""])?, "a.dll");
        assert_eq!(place(&["", &x])?, "X/a.dll");
        assert_eq!(place(&["", &x, plain])?, "X/a.dll", "p2 says nothing");
        assert_eq!(place(&["", &x, &requires(0, "x")])?, "X/a.dll");
        assert_eq!(place(&["", &x, &requires(1, "Z")])?, "Z/X/a.dll");
        assert!(place(&["", &x, &y]).is_err(), "they disagree");
        let over = format!("{y}requires.p1 = 'github:t/p1'");
        assert_eq!(place(&["", &x, &over])?, "Y/a.dll", "the outermost");
        assert!(place(&[&requires(1, "X"), &x]).is_err(), "a loop");
        Ok(())
    }

    #[test]
    fn can_insist_on_being_told() -> Result<()> {
        let folder = "in = { description = 'by the program', example = 'A/B' }";
        assert!(place(&[folder]).is_err());
        assert_eq!(place(&[folder, &requires(0, ".")])?, "a.dll");
        assert_eq!(place(&[folder, &requires(0, "X")])?, "X/a.dll");
        Ok(())
    }
}
