//! Warning players before they take mods into a game with anti-cheat. A game's package says if it has one.
//! Some also leave something in its folder, but others can't be seen from here, so it's only ever a help.

use crate::game::Game;
use crate::rel_path::fold;
use crate::resolve::{self, Packages};
use std::path::Path;

/// What their files and folders have in their names.
const KNOWN: [(&str, &str); 3] = [
    ("easyanticheat", "Easy Anti-Cheat"),
    ("start_protected_game", "Easy Anti-Cheat"),
    ("battleye", "BattlEye"),
];

/// Nothing if there are no mods, or no sign of any.
pub fn warn(game: &Game, packages: &Packages) {
    if resolve::no_mods(packages) {
        return;
    }
    let facts = resolve::game(packages).map(|(_, facts)| facts);
    let said = facts.and_then(|facts| facts.anti_cheat.clone());
    let found = || {
        let exe_dir = facts.and_then(|facts| facts.exe_dir.as_ref());
        let beside = exe_dir.and_then(|dir| find(&game.dir.join(dir.as_str())));
        find(&game.dir).or(beside).map(str::to_owned)
    };
    if let Some(name) = said.or_else(found) {
        say!(
            "  careful: this game has {name}, and any mod can get you banned, even one that doesn't cheat"
        );
    }
}

fn find(dir: &Path) -> Option<&'static str> {
    let entries = dir.read_dir().into_iter().flatten().flatten();
    let mut names = entries.map(|entry| fold(&entry.file_name().to_string_lossy()));
    names.find_map(|name| {
        let known = KNOWN.iter().find(|(part, _)| name.contains(part));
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
            ("Game.exe", None),
        ] {
            let dir = tempfile::tempdir()?;
            std::fs::create_dir(dir.path().join(name))?;
            assert_eq!(find(dir.path()), anti_cheat, "{name}");
        }
        assert_eq!(find(Path::new("/not/there")), None);
        Ok(())
    }
}
