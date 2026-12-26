//! Which folder each package's paths start in. A mod for one game knows that game's folders, so its paths
//! start at the top. One for any game, like a loader, has `in`, and whatever requires it says where it goes.

use crate::dest::{self, Dest};
use crate::manifest::{Manifest, Variant};
use crate::package_id::PackageId;
use crate::rel_path::{RelPath, fold, relocate};
use crate::resolve::{self, Packages};
use crate::takes::{self, Input};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// Only those that are told where to go.
#[derive(Debug, Default)]
pub struct Homes(BTreeMap<PackageId, RelPath>);

pub fn find(packages: &Packages) -> Result<Homes> {
    let mut homes = Homes::default();
    for (id, package) in packages {
        let takes = &package.manifest.place;
        if takes.is_none() && !knows_its_folders(id, &package.manifest) {
            bail!(
                "{id} has files and is for any game, so it needs an [in], for others to say where it goes"
            );
        }
        check_told(packages, id, takes.as_ref())?;
        if let Some(home) = home(packages, id, &[])? {
            homes.0.insert(id.clone(), home);
        }
    }
    Ok(homes)
}

/// Whether it's for one game, or has nothing that goes in a game's folder. The player's own sets are for one.
fn knows_its_folders(id: &PackageId, manifest: &Manifest) -> bool {
    let is_empty =
        |part: &Variant| part.files.is_empty() && part.edits.is_empty() && part.hide.is_empty();
    let has_none = manifest.settings.is_empty() && manifest.platforms.values().all(is_empty);
    manifest.game.is_some() || matches!(id, PackageId::Set(_)) || has_none
}

/// Stops unless everything that requires it says where it goes, or nothing does if it doesn't take that.
fn check_told(packages: &Packages, id: &PackageId, takes: Option<&Input>) -> Result<()> {
    let users = packages
        .iter()
        .filter(|(_, by)| by.manifest.requires.contains_key(id));
    for (by, user) in users {
        match (takes, user.manifest.places.contains_key(id)) {
            (Some(_), true) | (None, false) => {}
            (Some(place), false) => bail!(
                "{by} has to say where {id} goes, with in: {}. There may be a mod that has it for your game",
                takes::in_words(place)
            ),
            (None, true) => bail!("{by} says in for {id}, which doesn't take that"),
        }
    }
    Ok(())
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
                lock: Vec::new(),
                manifest: toml::from_str(&format!("description = ''\n{text}"))?,
            };
            packages.insert(format!("git+https://t/r#p{i}").try_into()?, package);
        }
        let id = "git+https://t/r#p0".to_owned().try_into()?;
        let path = "a.dll".to_owned().try_into()?;
        Ok(resolve(&find(&packages)?, &id, &path)?.to_string())
    }

    fn requires(i: usize, place: &str) -> String {
        format!("requires.p{i} = {{ mod = 'git+https://t/r#p{i}', in = '{place}' }}\n")
    }

    const IN: &str = "in = { description = 'by the program', example = 'A/B' }\n";

    #[test]
    fn goes_where_it_is_told() -> Result<()> {
        let (x, y) = (requires(0, "X"), requires(0, "Y"));
        assert_eq!(place(&[IN, &x])?, "X/a.dll");
        assert_eq!(place(&[IN, &requires(0, ".")])?, "a.dll");
        assert_eq!(place(&[IN, &x, &requires(0, "x")])?, "X/a.dll");
        let nested = format!("{IN}{x}");
        assert_eq!(place(&[IN, &nested, &requires(1, "Z")])?, "Z/X/a.dll");
        assert!(place(&[IN, &x, &y]).is_err(), "they disagree");
        let over = format!("{y}requires.p1 = 'git+https://t/r#p1'");
        assert_eq!(place(&[IN, &x, &over])?, "Y/a.dll", "the outermost");
        let around = format!("{IN}{}", requires(1, "X"));
        assert!(place(&[&around, &nested]).is_err(), "a loop");
        Ok(())
    }

    #[test]
    fn says_in_if_and_only_if_it_takes_that() -> Result<()> {
        let (x, plain) = (requires(0, "X"), "requires.p0 = 'git+https://t/r#p0'");
        let files = "platform.any.files.a = 'a'";
        let game = format!("game = 'git+https://t/r#g'\n{files}");
        assert!(place(&[IN, plain]).is_err());
        assert!(place(&[IN, &x, plain]).is_err(), "each of them");
        assert!(place(&[files, plain]).is_err(), "it needs one");
        assert_eq!(place(&[&game, plain])?, "a.dll");
        assert!(place(&[&game, &x]).is_err());
        assert_eq!(place(&["", plain])?, "a.dll", "it has no files");
        Ok(())
    }
}
