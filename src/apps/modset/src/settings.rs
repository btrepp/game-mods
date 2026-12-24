//! Settings that packages fix in ini-style files.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::dest::{self, Dest};
use crate::digest;
use crate::ini;
use crate::manifest::Package;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::resolve::{self, Packages};
use crate::state::Setting;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

/// As written: `key = value`, or `[section]` tables of them.
pub type Settings = BTreeMap<String, Entry>;

/// By section (`""` for none) and key.
pub type Values = BTreeMap<(String, String), Value>;

/// Everything to set, by file.
pub type Fixed = BTreeMap<Dest, Values>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Value(Value),
    Section(BTreeMap<String, Value>),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Whole(i64),
    Decimal(f64),
    Text(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(v) => write!(f, "{v}"),
            Self::Whole(v) => write!(f, "{v}"),
            Self::Decimal(v) => write!(f, "{v:?}"), // keeps the .0
            Self::Text(v) => f.write_str(v),
        }
    }
}

/// One setting's old and new value: `None` if it isn't there.
#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub section: String,
    pub key: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |value: &Option<String>| value.clone().unwrap_or_else(|| "not set".to_owned());
        write!(
            f,
            "[{}] {}: {} -> {}",
            self.section,
            self.key,
            shown(&self.from),
            shown(&self.to)
        )
    }
}

/// The file with its settings made, and what changed.
pub fn apply(file: &Values, before: &[u8]) -> Result<(Vec<u8>, Vec<Change>)> {
    let mut text = text(before)?;
    let mut changes = Vec::new();
    for ((section, key), value) in file {
        let value = value.to_string();
        let (after, from) = ini::set(&text, section, key, &value)?;
        if from.as_ref() != Some(&value) {
            text = after;
            changes.push(Change {
                section: section.clone(),
                key: key.clone(),
                from,
                to: Some(value),
            });
        }
    }
    Ok((text.into_bytes(), changes))
}

/// The file with settings back as they were, except ones that were changed since.
pub fn restore(settings: &[&Setting], before: &[u8]) -> Result<(Vec<u8>, Vec<Change>)> {
    let mut text = text(before)?;
    let mut changes = Vec::new();
    for Setting {
        section,
        key,
        value,
        was,
        ..
    } in settings
    {
        if let Some(after) = ini::restore(&text, section, key, value, was.as_deref())? {
            text = after;
            let (from, to) = (Some(value.clone()), was.clone());
            changes.push(Change {
                section: section.clone(),
                key: key.clone(),
                from,
                to,
            });
        }
    }
    Ok((text.into_bytes(), changes))
}

fn text(bytes: &[u8]) -> Result<String> {
    Ok(std::str::from_utf8(bytes)
        .context("it isn't UTF-8 text")?
        .to_owned())
}

/// Every package's settings, in the file it keeps them in.
pub fn merge(packages: &Packages, exe_dir: Option<&RelPath>) -> Result<Fixed> {
    let mut all = Fixed::new();
    for (id, package) in packages {
        let values = values(id, package, packages)?;
        if values.is_empty() {
            continue;
        }
        let file = package.manifest.settings_file.as_ref();
        let file =
            file.with_context(|| format!("{id} has no settings-file to put its settings in"))?;
        let dest = dest::resolve(file, exe_dir).with_context(|| format!("package {id}"))?;
        let file = all.entry(dest.clone()).or_default();
        for (at, value) in values {
            let before = file.insert(at.clone(), value.clone());
            if before.is_some_and(|before| before != value) {
                let (section, key) = at;
                bail!(
                    "{id} and another mod disagree on [{section}] {key} in {dest}; to pick one, require both in your set and put it in their settings there"
                );
            }
        }
    }
    Ok(all)
}

/// A package's own settings, overridden by what requires it.
fn values(id: &PackageId, package: &Package, packages: &Packages) -> Result<Values> {
    let mut asked: BTreeMap<(String, String), Vec<(&PackageId, Value)>> = BTreeMap::new();
    for (by, other) in packages {
        for (at, value) in other
            .manifest
            .requires
            .get(id)
            .map(flat)
            .unwrap_or_default()
        {
            asked.entry(at).or_default().push((by, value));
        }
    }
    let mut values = flat(&package.manifest.settings);
    for (at, said) in asked {
        let said = resolve::outermost(packages, said);
        let Some((first, value)) = said.first() else {
            continue;
        };
        if let Some((by, _)) = said.iter().find(|(_, other)| other != value) {
            let (section, key) = at;
            bail!(
                "{first} and {by} disagree on {id}'s [{section}] {key}; to pick one, require {id} in your set and put it in its settings there"
            );
        }
        values.insert(at, value.clone());
    }
    Ok(values)
}

fn flat(settings: &Settings) -> Values {
    let entries = |(name, entry): (&String, &Entry)| match entry {
        Entry::Value(value) => vec![((String::new(), name.clone()), value.clone())],
        Entry::Section(keys) => keys
            .iter()
            .map(|(key, value)| ((name.clone(), key.clone()), value.clone()))
            .collect(),
    };
    settings.iter().flat_map(entries).collect()
}

/// Makes the settings in the files about to be installed, adding files that no package has.
pub fn overlay(settings: &Fixed, wanted: &mut WantedFiles) -> Result<()> {
    for (path, file) in settings {
        let entry = wanted.entry(path.clone()).or_insert_with(|| Wanted {
            kind: Kind::Default,
            executable: false,
            sha256: digest::of(&[]),
            bytes: Vec::new(),
        });
        entry.bytes = apply(file, &entry.bytes)
            .with_context(|| format!("settings for {path}"))?
            .0;
        entry.sha256 = digest::of(&entry.bytes);
    }
    Ok(())
}

/// Marks the settings files that packages ship, as players may edit those.
pub fn mark(
    packages: &Packages,
    exe_dir: Option<&RelPath>,
    wanted: &mut WantedFiles,
) -> Result<()> {
    for (id, package) in packages {
        if let Some(file) = &package.manifest.settings_file {
            let dest = dest::resolve(file, exe_dir).with_context(|| format!("package {id}"))?;
            if let Some(file) = wanted.get_mut(&dest).filter(|f| f.kind == Kind::Shipped) {
                file.kind = Kind::ShippedSettings;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Origin;

    #[test]
    fn reads_sections_and_plain_values() -> Result<()> {
        let file = flat(&toml::from_str(
            "top = 1.0\n[Logging]\nOn = false\nLevel = 'All'",
        )?);
        let (text, changes) = apply(&file, b"[Logging]\nOn = true\nLevel = All\n")?;
        assert_eq!(
            String::from_utf8(text)?,
            "top = 1.0\n[Logging]\nOn = false\nLevel = All\n"
        );
        let changes: Vec<String> = changes.iter().map(ToString::to_string).collect();
        assert_eq!(
            changes,
            ["[] top: not set -> 1.0", "[Logging] On: true -> false"]
        );
        Ok(())
    }

    /// The loader's `k`, with these packages.
    fn merged(others: &[&str]) -> Result<Option<Value>> {
        let loader = "settings-file = 'a.cfg'\nsettings.self.S.k = 0";
        let mut packages = Packages::new();
        for (i, text) in std::iter::once(&loader).chain(others).enumerate() {
            let manifest =
                toml::from_str(&format!("description = ''\nplatform.any = {{}}\n{text}"))?;
            let origin = Origin::Local("".into());
            packages.insert(
                format!("github:t/p{i}").try_into()?,
                Package { origin, manifest },
            );
        }
        let all = merge(&packages, None)?;
        Ok(all.values().flat_map(BTreeMap::values).next().cloned())
    }

    #[test]
    fn overrides_in_order() -> Result<()> {
        let one = "requires.x = 'github:t/p0'\nsettings.x.S.k = 1";
        let two = "requires.y = 'github:t/p0'\nsettings.y.S.k = 2";
        assert_eq!(merged(&[])?, Some(Value::Whole(0)), "its own");
        assert_eq!(
            merged(&["requires.x = 'github:t/p0'"])?,
            Some(Value::Whole(0))
        );
        assert_eq!(
            merged(&[one, one])?,
            Some(Value::Whole(1)),
            "a mod that requires it"
        );
        assert!(merged(&[one, two]).is_err(), "mods disagree");
        let pack = "requires = { x = 'github:t/p0', a = 'github:t/p1', b = 'github:t/p2' }
                    settings.x.S.k = 4";
        let outer = "requires = { pack = 'github:t/p3', x = 'github:t/p0' }\nsettings.x.S.k = 5";
        let around = "requires.pack = 'github:t/p3'";
        assert_eq!(
            merged(&[one, two, pack])?,
            Some(Value::Whole(4)),
            "a set of them settles it"
        );
        assert_eq!(
            merged(&[one, two, pack, around, outer])?,
            Some(Value::Whole(5)),
            "and a set of sets settles that"
        );
        assert!(
            merged(&["settings.self.k = 1"]).is_err(),
            "nowhere to put it"
        );
        assert!(
            merged(&["settings-file = 'a.cfg'\nsettings.self.S.k = 5"]).is_err(),
            "same file, other value"
        );
        Ok(())
    }
}
