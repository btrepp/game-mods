//! `modset use`: changes which set a game's list names, and nothing else in it.

use crate::args::Use;
use crate::config::{self, ModList};
use crate::package_id::PackageId;
use anyhow::{Context, Result};
use std::io::ErrorKind;
use toml_edit::{DocumentMut, Item, Value};

pub fn run(asked: &Use) -> Result<()> {
    let Use { game, set, config } = asked;
    match set {
        Some(set) => switch(asked, set),
        None => {
            match config::list(config, game)?.set {
                Some(set) => say!("{game} uses {}", written(&set)),
                None => say!("{game} uses no set"),
            }
            say!("your sets: {}", config::sets(config).join(", "));
            Ok(())
        }
    }
}

fn switch(Use { game, config, .. }: &Use, set: &PackageId) -> Result<()> {
    if let PackageId::Set(name) = set {
        config::set(config, name)?; // before naming one that can't be used
    }
    let file = config::list_file(config, game);
    let text = match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        read => read.with_context(|| format!("reading {}", file.display()))?,
    };
    let text = with_set(&text, set).with_context(|| format!("in {}", file.display()))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&file, text).with_context(|| format!("writing {}", file.display()))?;
    say!(
        "{game} now uses {}; run `modset apply` to switch",
        written(set)
    );
    Ok(())
}

/// How it's written in a list.
fn written(set: &PackageId) -> String {
    match set {
        PackageId::Set(name) => name.to_string(),
        PackageId::GitHub(_) | PackageId::Link(_) => set.to_string(),
    }
}

/// Keeps everything else as it was, comments too.
fn with_set(text: &str, set: &PackageId) -> Result<String> {
    let mut list: DocumentMut = text.parse()?;
    let mut value = Value::from(written(set));
    match list.get_mut("set").and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            list.insert("set", Item::Value(value));
        }
    }
    let text = list.to_string();
    toml::from_str::<ModList>(&text)?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_the_set() -> Result<()> {
        let set = |text: &str, set: &str| with_set(text, &config::set_id(set.to_owned())?);
        let mods = "# mine\n[mods] # on\n'github:a/b' = true\n";
        assert_eq!(set("", "vr")?, "set = \"vr\"\n");
        assert_eq!(set(mods, "vr")?, format!("set = \"vr\"\n{mods}"));
        assert_eq!(
            set(&format!("set = 'tv' # now\n{mods}"), "github:a/pack")?,
            format!("set = \"github:a/pack\" # now\n{mods}")
        );
        assert!(set("mods = 3", "vr").is_err());
        Ok(())
    }
}
