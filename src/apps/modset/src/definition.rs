//! The file that says what a package is. Its name says which kind.

use crate::manifest::Manifest;
use crate::written_game::WrittenGame;
use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Mod,
    Game,
}

pub fn name(file: File) -> &'static str {
    match file {
        File::Mod => "modset.toml",
        File::Game => "game.toml",
    }
}

/// Which of them has this name, if it's one.
pub fn called(text: &str) -> Option<File> {
    [File::Mod, File::Game]
        .into_iter()
        .find(|file| name(*file) == text)
}

/// What a package's files say it is.
#[derive(Clone, Debug)]
pub struct Definition {
    pub manifest: Manifest,
    /// The mod's game, if that's in the same package.
    pub game: Option<Manifest>,
}

/// From the ones in its folder.
pub fn read(files: &[(File, Vec<u8>)]) -> Result<Definition> {
    let (a_mod, game) = (one(files, File::Mod)?, one(files, File::Game)?);
    match (a_mod, game) {
        (Some(manifest), Some(_)) if manifest.game.is_some() => bail!(
            "its game is the {} next to its {}, so that can't have game = as well",
            name(File::Game),
            name(File::Mod)
        ),
        (Some(manifest), None) if manifest.game.is_none() && !manifest.game_values.is_empty() => {
            bail!("values.game needs game = and the address of the game's package")
        }
        (Some(manifest), game) => Ok(Definition { manifest, game }),
        (None, Some(manifest)) => Ok(Definition {
            manifest,
            game: None,
        }),
        (None, None) => bail!(
            "it isn't a modset package: it has no {} or {}",
            name(File::Mod),
            name(File::Game)
        ),
    }
}

fn one(files: &[(File, Vec<u8>)], file: File) -> Result<Option<Manifest>> {
    let mut found = files.iter().filter(|(found, _)| *found == file);
    let first = found.next().map(|(_, bytes)| parse(file, bytes));
    if found.next().is_some() {
        bail!("it has more than one {}", name(file));
    }
    first.transpose()
}

fn parse(file: File, bytes: &[u8]) -> Result<Manifest> {
    let read = || -> Result<_> {
        let text = std::str::from_utf8(bytes)?;
        match file {
            File::Mod => Ok(toml::from_str(text)?),
            File::Game => Ok(toml::from_str::<WrittenGame>(text)?.into()),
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
        let game = "description = 'x'\nsteam = 1\nsettings.a = { path = 'a.ini', format = 'ini' }";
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
        let both = read(&[game(), a_mod("")])?;
        assert_eq!(both.manifest.description, "m");
        assert_eq!(both.game.map(|g| g.description).as_deref(), Some("g"));
        let only = read(&[game()])?;
        assert!(only.game.is_none() && game_facts(&only.manifest).is_some());
        let values = "values.game.config.k = 1";
        assert!(read(&[a_mod(values), game()]).is_ok());
        assert!(read(&[a_mod(values)]).is_err());
        assert!(read(&[]).is_err());
        assert!(read(&[a_mod(""), a_mod("")]).is_err());
        assert!(read(&[a_mod("game = 'github:t/g'"), game()]).is_err());
        Ok(())
    }
}
