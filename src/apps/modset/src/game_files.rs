//! Edits of the game's own files. modset puts a changed copy where the game looks, and keeps the original:
//! under its layer, or next to the copy with another name if mods go in the game's folder. The copy is made
//! from the original each time, so when Steam updates that, the next one has the update too.

use crate::collect::{Kind, Wanted};
use crate::content::{self, Content};
use crate::dest::{Dest, Root};
use crate::digest::Digest;
use crate::game::{self, Game};
use crate::game_dir;
use crate::hide::{self, Hiding};
use crate::settings::Settings;
use crate::state::{State, is_untouched};
use anyhow::{Result, bail};
use std::collections::BTreeSet;

/// For what would need more than one kind of undoing.
pub const START_OVER: &str = "Unapply the set first, then apply it again";

/// Those that modset has a changed copy of.
pub type Changed = BTreeSet<Dest>;

/// The game's own file, as it is without any mods. `game` has them where `state` says they are now.
pub fn original(
    game: &Game,
    state: &State,
    settings: &Settings,
    path: &Dest,
) -> Result<Option<Wanted>> {
    if path.root != Root::Game {
        return Ok(None);
    }
    if settings.contains_key(path) {
        bail!("{path} is the game's own, so mods can edit it or change its settings, but not both");
    }
    if state.notes.contains_key(path) || state.copies.contains_key(path) {
        bail!("mods changed settings in {path}, and now one edits it. {START_OVER}");
    }
    let Some(content) = read(game, state, path)? else {
        return Ok(None);
    };
    let sha256 = content::digest(&content)?;
    Ok(Some(Wanted {
        kind: Kind::Shipped,
        executable: game_dir::is_executable(&game::root(game, path.root)?, &path.path)?,
        over: Some(sha256.clone()),
        sha256,
        content,
    }))
}

fn read(game: &Game, state: &State, path: &Dest) -> Result<Option<Content>> {
    let tree = game::root(game, path.root)?;
    if tree.below.is_some() {
        if let Some(below) = game_dir::read_below(&tree, &path.path)? {
            return Ok(Some(below));
        }
    } else if state.changed.contains(path) {
        let now = game_dir::read(&tree, &path.path)?;
        let now = now.map(|now| content::digest(&now)).transpose()?;
        let was = state.files.get(path);
        // If it isn't modset's any more, Steam has put a newer one there.
        if now.is_none_or(|now| was.is_some_and(|was| is_untouched(was, &now)))
            && let Some(aside) = game_dir::read_aside(&tree, &path.path, &path.path)?
        {
            return Ok(Some(aside));
        }
    }
    let hiding = Hiding {
        put_back: state.hidden.iter().cloned().collect(),
        ..Hiding::default()
    };
    hide::read(game, &hiding, path)
}

/// Whether what's there is the original, so it has to be kept before the copy goes in its place.
pub fn is_original(file: &Wanted, now: Option<&Digest>) -> bool {
    file.over.is_some() && file.over.as_ref() == now
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest;
    use crate::state;
    use std::path::Path;

    fn game(dir: &Path, layer: Option<&Path>) -> Game {
        Game {
            name: String::new(),
            dir: dir.to_owned(),
            layer: layer.map(Path::to_owned),
            app_data: None,
            steam: None,
        }
    }

    /// What it finds, if modset had `made` something for this.
    fn found(game: &Game, made: Option<&str>) -> Result<Option<Vec<u8>>> {
        let path = Dest::try_from("A.exe".to_owned())?;
        let mut state = State::default();
        if let Some(made) = made {
            let made = state::owned(digest::of(made.as_bytes()));
            state.files.insert(path.clone(), made);
            state.changed.insert(path.clone());
        }
        let file = original(game, &state, &Settings::new(), &path)?;
        file.map(|file| content::into_bytes(file.content))
            .transpose()
    }

    #[test]
    fn finds_the_original_next_to_the_copy() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let (game, dir) = (game(dir.path(), None), dir.path());
        assert_eq!(found(&game, None)?, None);
        std::fs::write(dir.join("a.exe"), "1")?;
        assert_eq!(found(&game, None)?, Some(b"1".to_vec()));
        std::fs::rename(dir.join("a.exe"), dir.join("a.exe.modset-off"))?;
        // Interrupted before the copy was there.
        assert_eq!(found(&game, Some("1!"))?, Some(b"1".to_vec()));
        std::fs::write(dir.join("a.exe"), "1!")?;
        assert_eq!(found(&game, Some("1!"))?, Some(b"1".to_vec()));
        std::fs::write(dir.join("a.exe"), "2")?;
        assert_eq!(found(&game, Some("1!"))?, Some(b"2".to_vec()), "an update");
        Ok(())
    }

    #[test]
    fn finds_the_original_under_the_layer() -> Result<()> {
        let (dir, layer) = (tempfile::tempdir()?, tempfile::tempdir()?);
        let game = game(dir.path(), Some(layer.path()));
        std::fs::write(dir.path().join("a.exe"), "1")?;
        std::fs::write(layer.path().join("a.exe"), "1!")?;
        assert_eq!(found(&game, Some("1!"))?, Some(b"1".to_vec()));
        Ok(())
    }
}
