//! Warning players before they take mods into a game with anti-cheat. A game's package says if it has one.
//! Some also leave something in its folder, but others can't be seen from here, so it's only ever a help.

use crate::game::Game;
use crate::levels;
use crate::rel_path::fold;
use crate::resolve::{self, Packages};
use std::path::Path;

/// How the names of their files and folders start.
const KNOWN: [(&str, &str); 8] = [
    ("easyanticheat", "Easy Anti-Cheat"),
    ("start_protected_game", "Easy Anti-Cheat"),
    ("battleye", "BattlEye"),
    ("beservice", "BattlEye"),
    ("beclient", "BattlEye"),
    ("gameguard", "GameGuard"),
    ("xigncode", "XIGNCODE3"),
    ("anticheatexpert", "Anti-Cheat Expert"),
];

/// Nothing if there are no mods, or no sign of any.
pub fn warn(game: &Game, packages: &Packages) {
    if resolve::no_mods(packages) {
        return;
    }
    let facts = resolve::game(packages).map(|(_, facts)| facts);
    let said = facts.and_then(|facts| facts.anti_cheat.clone());
    let found = || find(&game.dir).map(str::to_owned);
    if let Some(name) = said.or_else(found) {
        say!(
            "  careful: this game has {name}, and any mod can get you banned, even one that doesn't cheat"
        );
    }
}

fn find(dir: &Path) -> Option<&'static str> {
    let mut all = levels::of(dir).flatten();
    all.find_map(|path| {
        let name = fold(&path.file_name()?.to_string_lossy());
        let known = KNOWN.iter().find(|(part, _)| name.starts_with(part));
        known.map(|(_, anti_cheat)| *anti_cheat)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn finds_what_ships_with_games() -> Result<()> {
        for (name, anti_cheat) in [
            ("EasyAntiCheat", Some("Easy Anti-Cheat")),
            ("battleye", Some("BattlEye")),
            ("Start_Protected_Game.exe", Some("Easy Anti-Cheat")),
            ("Game/Binaries/Win64/BEClient_x64.dll", Some("BattlEye")),
            ("Game.exe", None),
            ("Content/Maps/OldBattlEyeMap", None),
        ] {
            let dir = tempfile::tempdir()?;
            std::fs::create_dir_all(dir.path().join(name))?;
            assert_eq!(find(dir.path()), anti_cheat, "{name}");
        }
        assert_eq!(find(Path::new("/not/there")), None);
        Ok(())
    }
}
