//! The file that says what a package is. Its name says which kind.

use crate::lock::Locked;
use crate::manifest::{Game, Manifest};
use crate::shipped_lock;
use crate::written_game::WrittenGame;
use crate::written_game_place::beside;
use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Mod,
    Game,
    /// Next to one of those.
    Lock,
}

pub fn name(file: File) -> &'static str {
    match file {
        File::Mod => "modset.toml",
        File::Game => "game.toml",
        File::Lock => shipped_lock::NAME,
    }
}

/// Which of them has this name, if it's one.
pub fn called(text: &str) -> Option<File> {
    [File::Mod, File::Game, File::Lock]
        .into_iter()
        .find(|file| name(*file) == text)
}

/// What a package's files say it is.
#[derive(Clone, Debug)]
pub struct Definition {
    pub manifest: Manifest,
    /// The mod's game, if that's in the same package.
    pub game: Option<Manifest>,
    /// The versions that they were made with.
    pub lock: Vec<Locked>,
}

/// From the ones in its folder.
pub fn read(files: &[(File, Vec<u8>)]) -> Result<Definition> {
    let lock = one(files, File::Lock)?.map(|bytes| {
        shipped_lock::read(bytes).with_context(|| format!("its {}", shipped_lock::NAME))
    });
    let lock = lock.transpose()?.unwrap_or_default();
    let (a_mod, game) = (manifest(files, File::Mod)?, manifest(files, File::Game)?);
    match (a_mod, game) {
        (Some(manifest), game) => match (&manifest.game, &game) {
            (Some(Game::Beside), None) => bail!("there's no {} next to it", name(File::Game)),
            (Some(Game::Beside), Some(_)) | (_, None) => Ok(Definition {
                manifest,
                game,
                lock,
            }),
            (_, Some(_)) => bail!(
                "there's a {} next to it, so it should have game = {:?}",
                name(File::Game),
                beside()
            ),
        },
        (None, Some(manifest)) => Ok(Definition {
            manifest,
            game: None,
            lock,
        }),
        (None, None) => bail!(
            "it isn't a modset package: it has no {} or {}",
            name(File::Mod),
            name(File::Game)
        ),
    }
}

fn manifest(files: &[(File, Vec<u8>)], file: File) -> Result<Option<Manifest>> {
    one(files, file)?
        .map(|bytes| parse(file, bytes))
        .transpose()
}

fn one(files: &[(File, Vec<u8>)], file: File) -> Result<Option<&[u8]>> {
    let mut found = files.iter().filter(|(found, _)| *found == file);
    let first = found.next().map(|(_, bytes)| bytes.as_slice());
    if found.next().is_some() {
        bail!("it has more than one {}", name(file));
    }
    Ok(first)
}

fn parse(file: File, bytes: &[u8]) -> Result<Manifest> {
    let read = || -> Result<_> {
        let text = std::str::from_utf8(bytes)?;
        match file {
            File::Mod => Ok(toml::from_str(text)?),
            File::Game => Ok(toml::from_str::<WrittenGame>(text)?.try_into()?),
            File::Lock => bail!("it needs a {} next to it", name(File::Mod)),
        }
    };
    read().with_context(|| format!("its {}", name(file)))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::manifest::game_facts;

    /// A package that's only this file.
    pub fn alone(file: File, text: &str) -> Result<Manifest> {
        parse(file, text.as_bytes())
    }

    #[test]
    fn its_name_says_what_it_is() -> Result<()> {
        let game = "description = 'x'\nsteam = 1\nrequires.t = 'git+https://t/r#t'\nsettings.a = { path = 'a.ini', tool = 't' }";
        let read_game = alone(File::Game, game)?;
        assert!(game_facts(&read_game).is_some());
        assert!(read_game.platforms.is_empty());
        assert_eq!(read_game.settings.len(), 1);
        assert!(alone(File::Mod, game).is_err());
        assert!(alone(File::Mod, "description = 'x'\ngame.steam = 1").is_err());
        assert!(alone(File::Game, "description = 'x'\nplatform.any = {}").is_err());
        assert_eq!(called("game.toml"), Some(File::Game));
        assert_eq!(called("a/game.toml"), None);
        Ok(())
    }

    #[test]
    fn a_mod_can_bring_its_game() -> Result<()> {
        let a_mod = |text: &str| (File::Mod, format!("description = 'm'\n{text}").into_bytes());
        let game = || (File::Game, b"description = 'g'".to_vec());
        let with = "game = './game.toml'";
        let both = read(&[game(), a_mod(with)])?;
        assert_eq!(both.manifest.description, "m");
        assert_eq!(both.game.map(|g| g.description).as_deref(), Some("g"));
        let only = read(&[game()])?;
        assert!(only.game.is_none() && game_facts(&only.manifest).is_some());
        assert!(read(&[a_mod(with)]).is_err());
        assert!(read(&[a_mod(""), game()]).is_err());
        assert!(read(&[]).is_err());
        assert!(read(&[a_mod(""), a_mod("")]).is_err());
        assert!(read(&[a_mod("game = 'git+https://t/r#g'"), game()]).is_err());
        Ok(())
    }
}
