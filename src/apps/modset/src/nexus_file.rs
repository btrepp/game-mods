//! A file on Nexus Mods. It takes an account to get one, so the player does that in a browser.

use crate::link::Link;
use anyhow::{Context, Result, bail};
use std::fmt;

const SCHEME: &str = "nxm://";

/// Written `nxm://game/mods/1009/files/13475`, as Nexus's own links are.
///
/// Invariant: `game` is only small letters and digits, so it's one part of a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NexusFile {
    game: String,
    mod_id: u32,
    file_id: u32,
}

pub fn is_nexus(text: &str) -> bool {
    text.starts_with(SCHEME)
}

impl TryFrom<&str> for NexusFile {
    type Error = anyhow::Error;
    fn try_from(text: &str) -> Result<Self> {
        if text.contains('?') {
            bail!(
                "leave out the ? and what's after it: that's only for one player, and only for a while"
            );
        }
        parse(text).with_context(|| {
            format!("{text:?} isn't a file on Nexus, like {SCHEME}game/mods/12/files/345")
        })
    }
}

fn parse(text: &str) -> Option<NexusFile> {
    let mut parts = text.strip_prefix(SCHEME)?.split('/');
    let game = parts.next()?;
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let mut number = |before: &str| {
        let named = parts.next()? == before;
        parts.next()?.parse().ok().filter(|_| named)
    };
    let (mod_id, file_id) = (number("mods")?, number("files")?);
    let whole = !game.is_empty() && game.chars().all(plain) && parts.next().is_none();
    whole.then(|| NexusFile {
        game: game.to_owned(),
        mod_id,
        file_id,
    })
}

impl fmt::Display for NexusFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            game,
            mod_id,
            file_id,
        } = self;
        write!(f, "{SCHEME}{game}/mods/{mod_id}/files/{file_id}")
    }
}

/// Where to download exactly that file.
pub fn page(file: &NexusFile) -> Result<Link> {
    let NexusFile {
        game,
        mod_id,
        file_id,
    } = file;
    format!("https://www.nexusmods.com/{game}/mods/{mod_id}?tab=files&file_id={file_id}").try_into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_a_page() -> Result<()> {
        let text = "nxm://mechwarrior5mercenaries/mods/1009/files/13475";
        let file = NexusFile::try_from(text)?;
        assert_eq!(file.to_string(), text);
        assert_eq!(
            page(&file)?.as_str(),
            "https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009?tab=files&file_id=13475"
        );
        Ok(())
    }

    #[test]
    fn is_one_whole_file() {
        for bad in [
            "nxm://game/mods/1",
            "nxm://game/mods/1/files/2/3",
            "nxm://game/mods/1/files/x",
            "nxm://game/files/1/mods/2",
            "nxm://Ga.me/mods/1/files/2",
            "nxm:///mods/1/files/2",
            "nxm://game/collections/1/revisions/2",
            "nxm://game/mods/1/files/2?key=secret&expires=1",
        ] {
            assert!(NexusFile::try_from(bad).is_err(), "{bad}");
        }
    }
}
