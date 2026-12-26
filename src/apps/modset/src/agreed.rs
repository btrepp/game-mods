//! Launch commands from packages, which can run anything on the computer. So the player sees each,
//! and agrees to it once.

use crate::ask;
use crate::dirs;
use crate::game_dir;
use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub type Commands<'a> = Vec<(&'a PackageId, &'a String)>;

/// By package. For every game, as it's the same command in each.
type Agreed = BTreeMap<String, BTreeSet<String>>;

pub fn show(commands: &Commands) {
    for (id, command) in commands {
        say!("  {id} starts the game with: {}", visible(command));
    }
}

/// Stops if there's one that the player doesn't agree to. Only asks if they `can_answer`.
pub fn check(commands: &Commands, can_answer: bool) -> Result<()> {
    let file = file()?;
    let mut agreed = load(&file)?;
    let new = new(commands, &agreed);
    if new.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = new.iter().map(|(id, _)| id.to_string()).collect();
    let ids = ids.join(" and ");
    let can_answer = can_answer && ask::can();
    if can_answer {
        say!("  a launch command can run anything on your computer, not just the game");
    }
    if !(can_answer && ask::yes(&format!("  Do you trust the one from {ids}?"))) {
        bail!(
            "nothing changed: you haven't agreed to the launch command of {ids}; apply the set in a \
             terminal to do that, or put launch.command = '…' in it, under [platform.any], to use that instead"
        );
    }
    for (id, command) in new {
        let known = agreed.entry(id.to_string()).or_default();
        known.insert(command.clone());
    }
    let dir = file.parent().context("no folder for it")?;
    std::fs::create_dir_all(dir)?;
    game_dir::replace(&file, serde_json::to_vec_pretty(&agreed)?)
}

/// The player wrote their own sets, so what those say is fine.
fn new<'a>(commands: &Commands<'a>, agreed: &Agreed) -> Commands<'a> {
    let is_new = |id: &PackageId, command: &String| {
        let known = agreed.get(&id.to_string());
        !matches!(id, PackageId::Set(_)) && !known.is_some_and(|known| known.contains(command))
    };
    let mut new = commands.clone();
    new.retain(|(id, command)| is_new(id, command));
    new
}

/// With nothing that a terminal could act on, or not show.
fn visible(command: &str) -> String {
    let plain = |c: char| matches!(c, '"' | '\'' | '\\');
    let show = |c: char| match plain(c) {
        true => c.to_string(),
        false => c.escape_debug().to_string(),
    };
    command.chars().map(show).collect()
}

fn load(file: &Path) -> Result<Agreed> {
    let shown = file.display();
    match std::fs::read(file) {
        Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| format!("{shown} is damaged")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Agreed::new()),
        Err(e) => Err(e).with_context(|| format!("reading {shown}")),
    }
}

fn file() -> Result<PathBuf> {
    let games = dirs::state()?;
    let dir = games.parent().context("no folder for modset's records")?;
    Ok(dir.join("agreed-commands.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_ones_from_others() -> Result<()> {
        let id = |text: &str| PackageId::try_from(text.to_owned());
        let (theirs, own) = (id("git+https://t/r#a")?, id("set:mine")?);
        let (old, changed) = ("a %command%".to_owned(), "b %command%".to_owned());
        let agreed = Agreed::from([(theirs.to_string(), BTreeSet::from([old.clone()]))]);
        assert!(new(&vec![(&theirs, &old), (&own, &changed)], &agreed).is_empty());
        let other = id("git+https://t/r#b")?;
        let both = vec![(&theirs, &changed), (&other, &old)];
        assert_eq!(new(&both, &agreed), both);
        Ok(())
    }

    #[test]
    fn hides_nothing() {
        assert_eq!(visible("A=\"b\" ./é.sh"), "A=\"b\" ./é.sh");
        assert_eq!(
            visible("rm\u{1b}[2K\r\u{202e}x"),
            "rm\\u{1b}[2K\\r\\u{202e}x"
        );
    }
}
