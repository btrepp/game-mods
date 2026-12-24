//! `modset game …`: changes a game's list.

use crate::package_id::PackageId;
use toml_edit::{DocumentMut, Item, Value};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, ModList};
    use crate::edit::text_of;
    use anyhow::Result;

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
