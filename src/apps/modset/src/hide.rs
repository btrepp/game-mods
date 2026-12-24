//! The game's own files that a mod wants out of the way. They're renamed, and put back once nothing
//! asks for that. Steam can bring them back in the meantime: then the newer ones are what counts.

use crate::choice::Choices;
use crate::collect::WantedFiles;
use crate::content::Content;
use crate::dest::{self, Dest, Root};
use crate::game::{self, Game};
use crate::game_dir;
use crate::platform::AllChosen;
use crate::rel_path::{self, RelPath};
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;

/// Files or folders in the game folder.
pub type Hidden = BTreeSet<Dest>;

#[derive(Debug, Default)]
pub struct Hiding {
    /// There now, and to be moved.
    pub hide: Vec<Dest>,
    pub put_back: Vec<Dest>,
    /// All that are hidden afterwards.
    pub hidden: Hidden,
}

/// What the packages want out of the way.
pub fn wanted(
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<Hidden> {
    let mut all = Hidden::new();
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            continue;
        }
        for path in chosen.parts.iter().flat_map(|part| &part.hide) {
            let dest = dest::resolve(path, exe_dir).with_context(|| format!("package {id}"))?;
            if dest.root != Root::Game || dest.path == RelPath::folder() {
                bail!("{id} can only hide something in the game folder, not {dest}");
            }
            all.insert(dest);
        }
    }
    Ok(all)
}

/// Stops if something would be installed where nothing should be.
pub fn check(hidden: &Hidden, files: &WantedFiles) -> Result<()> {
    for folder in hidden {
        if let Some(file) = files.keys().find(|file| is_in(file, folder)) {
            bail!("one mod hides {folder}, and another needs {file}");
        }
    }
    Ok(())
}

pub fn plan(
    wanted: Hidden,
    before: &Hidden,
    is_there: impl Fn(&Dest) -> Result<bool>,
    is_aside: impl Fn(&Dest) -> Result<bool>,
) -> Result<Hiding> {
    let mut hiding = Hiding::default();
    for path in before.difference(&wanted) {
        if is_aside(path)? {
            hiding.put_back.push(path.clone());
        }
    }
    for path in wanted {
        if is_there(&path)? {
            hiding.hide.push(path.clone());
            hiding.hidden.insert(path);
        } else if is_aside(&path)? {
            hiding.hidden.insert(path);
        }
    }
    Ok(hiding)
}

/// A file's contents as they'll be once `put_back` is.
pub fn read(game: &Game, hiding: &Hiding, file: &Dest) -> Result<Option<Content>> {
    let root = game::root(game, file.root)?;
    let now = game_dir::read(&root, &file.path)?;
    let folder = hiding.put_back.iter().find(|folder| is_in(file, folder));
    match (now, folder) {
        (Some(now), _) => Ok(Some(now)),
        (None, None) => Ok(None),
        (None, Some(folder)) => game_dir::read_aside(&root, &folder.path, &file.path),
    }
}

fn is_in(file: &Dest, folder: &Dest) -> bool {
    file.root == folder.root && rel_path::is_in(&file.path, &folder.path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_and_puts_back() -> Result<()> {
        let all = |paths: &[&str]| -> Result<Hidden> {
            let dests = paths.iter().map(|path| Dest::try_from((*path).to_owned()));
            dests.collect()
        };
        // (hide, put back, hidden)
        let counts = |wanted, before, there: bool, aside: bool| -> Result<_> {
            let made = plan(all(wanted)?, &all(before)?, |_| Ok(there), |_| Ok(aside))?;
            Ok((made.hide.len(), made.put_back.len(), made.hidden.len()))
        };
        assert_eq!(counts(&["a"], &[], true, false)?, (1, 0, 1));
        assert_eq!(counts(&["a"], &["A"], false, true)?, (0, 0, 1), "already");
        assert_eq!(
            counts(&["a"], &["a"], true, true)?,
            (1, 0, 1),
            "Steam's back"
        );
        assert_eq!(counts(&["a"], &[], false, false)?, (0, 0, 0), "never there");
        assert_eq!(counts(&[], &["a"], false, true)?, (0, 1, 0));
        assert_eq!(counts(&[], &["a"], true, false)?, (0, 0, 0), "gone already");
        Ok(())
    }
}
