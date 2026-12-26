//! Files of mods that the player changed in the game. Their set can keep those, as files of its own: a set's
//! go over its mods'.

use crate::ask;
use crate::collect::{Kind, WantedFiles};
use crate::config;
use crate::content;
use crate::dest::Dest;
use crate::digest::Digest;
use crate::edit;
use crate::edit_set;
use crate::game::{self, Game};
use crate::game_dir;
use crate::manifest::{Manifest, Package};
use crate::plan::Plan;
use crate::rel_path::{RelPath, is_in, relocate};
use crate::set_name::SetName;
use crate::state::{Owned, OwnedFiles, is_untouched};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::Path;

/// Files just as their packages have them.
pub type Shipped = BTreeMap<Dest, Digest>;

pub fn shipped(wanted: &WantedFiles) -> Shipped {
    let files = wanted.iter().filter(|(_, file)| file.over.is_none());
    files
        .map(|(path, file)| (path.clone(), file.sha256.clone()))
        .collect()
}

/// Without those that tools changed since. A tool may not know what to do with the player's.
pub fn still_shipped(mut before: Shipped, wanted: &WantedFiles) -> Shipped {
    before.retain(|path, sha256| {
        let file = wanted.get(path);
        file.is_some_and(|file| file.kind == Kind::Shipped && file.sha256 == *sha256)
    });
    before
}

/// Where the set has a file, or can.
#[derive(Debug, PartialEq, Eq)]
enum Place {
    New(RelPath),
    Own(RelPath),
}

struct Tweak<'a> {
    path: &'a Dest,
    place: Place,
    /// Whether the mod has another version of it by now.
    is_behind: bool,
}

/// Whether the set has any of them now, so that it's another plan.
pub fn offer(
    config: &Path,
    set: &SetName,
    game: &Game,
    plan: &Plan,
    shipped: &Shipped,
    owned: &OwnedFiles,
) -> Result<bool> {
    if plan.touched.is_empty() || !ask::can() {
        return Ok(false);
    }
    let package = config::set(config, set)?;
    let sets = config::sets_dir(config);
    let mut tweaks = Vec::new();
    for path in &plan.touched {
        let (Some(now), Some(was)) = (shipped.get(path), owned.get(path)) else {
            continue;
        };
        if let Some(place) = place(&package, set, path)?
            && can_go(&sets, &place, was)?
        {
            let is_behind = !is_untouched(was, now);
            tweaks.push(Tweak {
                path,
                place,
                is_behind,
            });
        }
    }
    if tweaks.is_empty() {
        return Ok(false);
    }
    say!("  your set {set} can keep your changes to these, and use yours from now on:");
    for Tweak {
        path, is_behind, ..
    } in &tweaks
    {
        let behind = match is_behind {
            true => " (the mod has a new one, which you wouldn't get)",
            false => "",
        };
        say!("    {path}{behind}");
    }
    if !ask::yes("  Keep them in your set?") {
        return Ok(false);
    }
    keep(config, set, game, &tweaks)?;
    Ok(true)
}

/// The files first, so that the set never names one that isn't there.
fn keep(config: &Path, set: &SetName, game: &Game, tweaks: &[Tweak]) -> Result<()> {
    let sets = game_dir::plain(&config::sets_dir(config));
    for Tweak { path, place, .. } in tweaks {
        let (Place::New(to) | Place::Own(to)) = place;
        let from = game::root(game, path.root)?;
        let content = game_dir::read(&from, &path.path)?.with_context(|| format!("no {path}"))?;
        let executable = game_dir::is_executable(&from, &path.path)?;
        game_dir::write(&sets, to, &content, executable)?;
    }
    edit::file::<Manifest>(&config::set_file(config, set), |text| {
        for Tweak { path, place, .. } in tweaks {
            match place {
                Place::New(from) => edit_set::add_file(text, from, path)?,
                Place::Own(_) => {}
            }
        }
        Ok(())
    })
}

/// None if the set has something there that isn't a file next to it.
fn place(set: &Package, name: &SetName, path: &Dest) -> Result<Option<Place>> {
    let variants = || set.manifest.platforms.values();
    if variants().any(|variant| variant.source.is_some()) {
        return Ok(None); // its files come from that
    }
    for (from, to) in variants().flat_map(|variant| &variant.files) {
        let to = Dest::try_from(to.to_string())?;
        if to.root == path.root && is_in(&path.path, &to.path) {
            return Ok(relocate(&path.path, &to.path, from).map(Place::Own));
        }
    }
    let new = format!("{name}-files/{path}").try_into()?;
    Ok(Some(Place::New(new)))
}

/// Whether nothing of the player's is lost by putting it there.
fn can_go(sets: &Path, place: &Place, was: &Owned) -> Result<bool> {
    let now = |path: &RelPath| game_dir::read(&game_dir::plain(sets), path);
    match place {
        Place::New(path) => match now(path)? {
            None => Ok(true),
            Some(_) => bail!(
                "{} is there already, but your set doesn't use it: move it, and apply again",
                sets.join(path.as_str()).display()
            ),
        },
        Place::Own(path) => match now(path)? {
            None => Ok(false),
            Some(file) => Ok(is_untouched(was, &content::digest(&file)?)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest;
    use crate::manifest::Origin;
    use crate::state;

    fn placed(set: &str, path: &str) -> Result<Option<Place>> {
        let package = Package {
            origin: Origin::Local(".".into()),
            lock: Vec::new(),
            manifest: toml::from_str(&format!("description = ''\n{set}"))?,
        };
        let name = "vr".to_owned().try_into()?;
        place(&package, &name, &path.to_owned().try_into()?)
    }

    #[test]
    fn finds_a_place_in_the_set() -> Result<()> {
        let new = |path: &str| anyhow::Ok(Some(Place::New(path.to_owned().try_into()?)));
        let own = |path: &str| anyhow::Ok(Some(Place::Own(path.to_owned().try_into()?)));
        assert_eq!(placed("", "a/b.txt")?, new("vr-files/a/b.txt")?);
        assert_eq!(
            placed("", "%APPDATA%/b.txt")?,
            new("vr-files/%APPDATA%/b.txt")?
        );
        let file = "platform.any.files.'mine.txt' = 'a/b.txt'";
        assert_eq!(placed(file, "a/b.txt")?, own("mine.txt")?);
        assert_eq!(placed(file, "a/c.txt")?, new("vr-files/a/c.txt")?);
        let folder = "platform.any.files.'mine' = 'a'";
        assert_eq!(placed(folder, "a/b.txt")?, own("mine/b.txt")?);
        assert_eq!(placed(folder, "A/b.txt")?, None, "the same to Windows");
        let source = "source = { url = 'https://t/a.zip', sha256 = '".to_owned();
        let source = format!("[platform.any]\n{source}{}' }}", digest::of(b""));
        assert_eq!(placed(&source, "a/b.txt")?, None);
        Ok(())
    }

    #[test]
    fn loses_nothing() -> Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::write(dir.path().join("a"), "old")?;
        let at = |path: &str| RelPath::try_from(path.to_owned());
        let (old, other) = (
            state::owned(digest::of(b"old")),
            state::owned(digest::of(b"x")),
        );
        assert!(can_go(dir.path(), &Place::New(at("b")?), &old)?);
        assert!(can_go(dir.path(), &Place::New(at("a")?), &old).is_err());
        assert!(can_go(dir.path(), &Place::Own(at("a")?), &old)?);
        assert!(
            !can_go(dir.path(), &Place::Own(at("a")?), &other)?,
            "both changed"
        );
        assert!(!can_go(dir.path(), &Place::Own(at("b")?), &old)?);
        Ok(())
    }
}
