//! `modset game …`: changes a game's list.

use crate::package_id::PackageId;
use anyhow::{Context, Result, bail};
use toml_edit::{DocumentMut, Item, Table, TableLike, Value};

/// Turns a mod on.
pub fn add(list: &mut DocumentMut, package: &PackageId) -> Result<()> {
    let mods = list
        .entry("mods")
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_like_mut()
        .context("mods isn't a table")?;
    let Some(key) = key_of(mods, package) else {
        mods.insert(&package.to_string(), Item::Value(Value::from(true)));
        return Ok(());
    };
    match mods.get_mut(&key) {
        Some(Item::Value(Value::Boolean(on))) => {
            let mut now = toml_edit::Formatted::new(true);
            *now.decor_mut() = on.decor().clone();
            *on = now;
        }
        // It says how, and is on unless it says otherwise.
        Some(choice) => {
            choice
                .as_table_like_mut()
                .and_then(|how| how.remove("enabled"));
        }
        None => {}
    }
    Ok(())
}

pub fn remove(list: &mut DocumentMut, package: &PackageId) -> Result<()> {
    let mods = list.get_mut("mods").and_then(Item::as_table_like_mut);
    let there = mods.and_then(|mods| {
        let key = key_of(mods, package)?;
        mods.remove(&key)
    });
    if there.is_none() {
        bail!("{package} isn't in its mods; if its set has it, remove it from there");
    }
    Ok(())
}

/// Changes which set it uses.
pub fn use_set(list: &mut DocumentMut, set: &PackageId) {
    let mut value = Value::from(set_name(set));
    match list.get_mut("set").and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            list.insert("set", Item::Value(value));
        }
    }
}

/// How a set is written in a list.
pub fn set_name(set: &PackageId) -> String {
    match set {
        PackageId::Set(name) => name.to_string(),
        PackageId::GitHub(_) | PackageId::Link(_) => set.to_string(),
    }
}

/// The package's key as it's written there, which may be another way.
fn key_of(mods: &dyn TableLike, package: &PackageId) -> Option<String> {
    let same = |key: &str| PackageId::try_from(key.to_owned()).is_ok_and(|id| id == *package);
    let mut keys = mods.iter().map(|(key, _)| key.to_owned());
    keys.find(|key| same(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, ModList};
    use crate::edit::text_of;

    fn package() -> Result<PackageId> {
        "github:a/b#c".to_owned().try_into()
    }

    #[test]
    fn turns_a_mod_on() -> Result<()> {
        let package = package()?;
        let add = |text: &str| text_of::<ModList>(text, |list| add(list, &package));
        let on = "[mods]\n\"github:a/b#c\" = true\n";
        assert_eq!(add("")?, on);
        assert_eq!(add(on)?, on);
        assert_eq!(
            add("set = 'x'\n[mods] # mine\n'github:a/x' = false\n")?,
            "set = 'x'\n[mods] # mine\n'github:a/x' = false\n\"github:a/b#c\" = true\n"
        );
        assert_eq!(
            add("[mods]\n'github:A/b#c' = false # why\n")?,
            "[mods]\n'github:A/b#c' = true # why\n"
        );
        let mirror =
            add("[mods]\n'github:a/b#c' = { from = 'https://a.b/c.zip', enabled = false }\n")?;
        assert!(mirror.contains("https://a.b/c.zip") && !mirror.contains("enabled"));
        assert!(add("mods = 3").is_err());
        Ok(())
    }

    #[test]
    fn takes_a_mod_out() -> Result<()> {
        let package = package()?;
        let remove = |text: &str| text_of::<ModList>(text, |list| remove(list, &package));
        assert_eq!(
            remove("[mods]\n'github:a/b#c' = true\n'github:a/x' = true\n")?,
            "[mods]\n'github:a/x' = true\n"
        );
        assert!(remove("[mods]\n'github:a/x' = true\n").is_err());
        assert!(remove("").is_err());
        Ok(())
    }

    #[test]
    fn changes_only_the_set() -> Result<()> {
        let set = |text: &str, set: &str| {
            let set = config::set_id(set.to_owned())?;
            text_of::<ModList>(text, |list| {
                use_set(list, &set);
                Ok(())
            })
        };
        let mods = "# mine\n[mods] # on\n'github:a/b' = true\n";
        assert_eq!(set("", "vr")?, "set = \"vr\"\n");
        assert_eq!(set(mods, "vr")?, format!("set = \"vr\"\n{mods}"));
        assert_eq!(
            set(&format!("set = 'tv' # now\n{mods}"), "github:a/pack")?,
            format!("set = \"github:a/pack\" # now\n{mods}")
        );
        Ok(())
    }
}
