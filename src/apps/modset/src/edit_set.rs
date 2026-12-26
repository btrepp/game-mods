//! Changes to one of the player's sets.

use crate::package_id::{self, PackageId};
use crate::set_name::SetName;
use anyhow::{Context, Result, bail};
use toml_edit::{DocumentMut, Item, Table, TableLike};

/// Gives a new one what every set has.
pub fn start(set: &mut DocumentMut, name: &SetName) {
    if set.is_empty() {
        set.insert("description", Item::Value(name.to_string().into()));
        set.insert("requires", Item::Table(Table::new()));
    }
}

pub fn add(set: &mut DocumentMut, package: &PackageId) -> Result<()> {
    let requires = set
        .entry("requires")
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_like_mut()
        .context("requires isn't a table")?;
    if key_of(requires, package).is_none() {
        let key = free_key(requires, package);
        requires.insert(&key, Item::Value(package.to_string().into()));
    }
    Ok(())
}

/// Which game it's for, if it doesn't say yet.
pub fn set_game(set: &mut DocumentMut, game: &PackageId) -> Result<()> {
    let now = set.get("game").and_then(Item::as_str);
    match now
        .map(|now| PackageId::try_from(now.to_owned()))
        .transpose()?
    {
        None => {
            set.insert("game", Item::Value(game.to_string().into()));
            Ok(())
        }
        Some(now) if now == *game => Ok(()),
        Some(now) => bail!("it's for {now} already; for another game, start another set"),
    }
}

/// Takes its settings out too, as they'd be for nothing.
pub fn remove(set: &mut DocumentMut, package: &PackageId) -> Result<()> {
    let requires = set.get_mut("requires").and_then(Item::as_table_like_mut);
    let Some((requires, key)) = requires.and_then(|requires| {
        let key = key_of(requires, package)?;
        Some((requires, key))
    }) else {
        bail!("{package} isn't in there itself; `modset list` shows what is");
    };
    requires.remove(&key);
    let settings = set.get_mut("settings").and_then(Item::as_table_like_mut);
    settings.and_then(|settings| settings.remove(&key));
    Ok(())
}

fn key_of(requires: &dyn TableLike, package: &PackageId) -> Option<String> {
    let same = |item: &Item| {
        let id = item.as_str().or_else(|| item.get("mod")?.as_str());
        let id = id.map(|id| PackageId::try_from(id.to_owned()));
        id.is_some_and(|id| id.is_ok_and(|id| id == *package))
    };
    let mut entries = requires.iter();
    entries
        .find(|(_, item)| same(item))
        .map(|(key, _)| key.to_owned())
}

/// Something short to call it in the file, that nothing else there is called.
fn free_key(requires: &dyn TableLike, package: &PackageId) -> String {
    let name = package_id::short(package);
    let numbered = (2..).map(|n: u32| format!("{name}-{n}"));
    std::iter::once(name.clone())
        .chain(numbered)
        .find(|key| key != "self" && !requires.contains_key(key))
        .unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::text_of;
    use crate::manifest::Manifest;

    #[test]
    fn puts_mods_in_and_out() -> Result<()> {
        let name: SetName = "vr".to_owned().try_into()?;
        let id = |id: &str| PackageId::try_from(id.to_owned());
        let add = |text: &str, to: &str| {
            let to = id(to)?;
            text_of::<Manifest>(text, |set| {
                start(set, &name);
                add(set, &to)
            })
        };
        let remove = |text: &str, it: &str| {
            let it = id(it)?;
            text_of::<Manifest>(text, |set| remove(set, &it))
        };
        let one = add("", "git+https://a/r#c")?;
        assert_eq!(
            one,
            "description = \"vr\"\n\n[requires]\nc = \"git+https://a/r#c\"\n"
        );
        assert_eq!(add(&one, "git+https://a/r#c")?, one);
        let two = add(&one, "git+https://x.y/c.git")?;
        assert!(two.contains("#c\"\nc-2 = \"git+https://x.y/c.git\"\n"));
        let set = format!("{two}\n[settings.c-2.S]\nk = 1\n");
        assert_eq!(
            remove(&set, "git+https://x.y/c.git")?.trim_end(),
            one.trim_end()
        );
        assert!(
            remove(&one, "git+https://a/r#c")?.contains("[requires]"),
            "empty"
        );
        let placed = "description = ''\n[requires]\nc = { mod = 'git+https://a/r#c', in = 'x' }\n";
        assert_eq!(add(placed, "git+https://a/r#c")?, placed);
        assert!(!remove(placed, "git+https://a/r#c")?.contains("mod"));
        assert!(remove(&two, "git+https://a/r#other").is_err());
        let for_game = |text: &str, game: &str| {
            let game = id(game)?;
            text_of::<Manifest>(text, |set| set_game(set, &game))
        };
        let with = for_game(&one, "git+https://a/r#game")?;
        let is = "description = \"vr\"\ngame = \"git+https://a/r#game\"\n\n[requires]\n";
        assert!(with.starts_with(is), "{with}");
        assert_eq!(for_game(&with, "git+https://a/r#game")?, with);
        assert!(for_game(&with, "git+https://a/r#other").is_err());
        assert!(add(&one, "set:base")?.contains("base = \"set:base\""));
        Ok(())
    }
}
