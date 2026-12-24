//! Settings that packages fix in ini-style files.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::dest::{self, Dest};
use crate::digest;
use crate::ini;
use crate::manifest::{Manifest, Package, game_facts};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::resolve::{self, Packages};
use crate::state::Setting;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

/// A file that a package keeps its settings in.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsFile {
    pub path: RelPath,
    pub format: Format,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Ini,
}

/// As written, by the file's name: `key = value`, or `[section]` tables of them.
pub type Asked = BTreeMap<String, BTreeMap<String, Entry>>;

/// A file's name, the section (`""` for none) and the key.
type At = (String, String, String);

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

/// Every package's values, in the files it keeps them in.
pub fn merge(packages: &Packages, exe_dir: Option<&RelPath>) -> Result<Fixed> {
    let mut all = Fixed::new();
    for (id, package) in packages {
        for ((name, section, key), value) in values(id, package, packages)? {
            let SettingsFile { path, format } = file(id, &package.manifest, &name)?;
            let Format::Ini = format; // the only one so far
            let dest = dest::resolve(path, exe_dir).with_context(|| format!("package {id}"))?;
            let values = all.entry(dest.clone()).or_default();
            let before = values.insert((section.clone(), key.clone()), value.clone());
            if before.is_some_and(|before| before != value) {
                bail!(
                    "{id} and another package disagree on [{section}] {key} in {dest}; to pick one, require both in your set and give both the same value there"
                );
            }
        }
    }
    Ok(all)
}

fn file<'a>(id: &PackageId, manifest: &'a Manifest, name: &str) -> Result<&'a SettingsFile> {
    let files = &manifest.settings;
    files.get(name).with_context(|| {
        let has: Vec<&str> = files.keys().map(String::as_str).collect();
        match has.as_slice() {
            [] => format!("{id} has no settings files, so there's no {name:?} to set values in"),
            _ => format!(
                "{id} has no settings file called {name:?}, only {}",
                has.join(", ")
            ),
        }
    })
}

/// What a package says about `id`'s settings. A set has one game, so what mods say about theirs
/// is about that one, whatever address they have for it.
fn asks<'a>(by: &'a Manifest, id: &PackageId, manifest: &Manifest) -> Option<&'a Asked> {
    match game_facts(manifest) {
        Some(_) => Some(&by.game_values),
        None => by.requires.get(id),
    }
}

/// A package's own values, overridden by what requires it.
fn values(id: &PackageId, package: &Package, packages: &Packages) -> Result<BTreeMap<At, Value>> {
    let mut asked: BTreeMap<At, Vec<(&PackageId, Value)>> = BTreeMap::new();
    for (by, other) in packages {
        let asks = asks(&other.manifest, id, &package.manifest);
        for (at, value) in asks.map(flat).unwrap_or_default() {
            asked.entry(at).or_default().push((by, value));
        }
    }
    let mut values = flat(&package.manifest.values);
    for (at, said) in asked {
        let said = resolve::outermost(packages, said);
        let Some((first, value)) = said.first() else {
            continue;
        };
        if let Some((by, _)) = said.iter().find(|(_, other)| other != value) {
            let (file, section, key) = at;
            bail!(
                "{first} and {by} disagree on [{section}] {key} in {id}'s {file}; to pick one, give it a value in your set"
            );
        }
        values.insert(at, value.clone());
    }
    Ok(values)
}

fn flat(asked: &Asked) -> BTreeMap<At, Value> {
    let mut all = BTreeMap::new();
    for (file, entries) in asked {
        for (name, entry) in entries {
            match entry {
                Entry::Value(value) => {
                    all.insert((file.clone(), String::new(), name.clone()), value.clone());
                }
                Entry::Section(keys) => all.extend(keys.iter().map(|(key, value)| {
                    ((file.clone(), name.clone(), key.clone()), value.clone())
                })),
            }
        }
    }
    all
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
        for file in package.manifest.settings.values() {
            let dest =
                dest::resolve(&file.path, exe_dir).with_context(|| format!("package {id}"))?;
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
        let asked = toml::from_str("[f]\ntop = 1.0\n[f.Logging]\nOn = false\nLevel = 'All'")?;
        let file = flat(&asked)
            .into_iter()
            .map(|((_, section, key), value)| ((section, key), value))
            .collect();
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
        let loader = "settings.f = { path = 'a.cfg', format = 'ini' }\nvalues.self.f.S.k = 0";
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
        let one = "requires.x = 'github:t/p0'\nvalues.x.f.S.k = 1";
        let two = "requires.y = 'github:t/p0'\nvalues.y.f.S.k = 2";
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
                    values.x.f.S.k = 4";
        let outer = "requires = { pack = 'github:t/p3', x = 'github:t/p0' }\nvalues.x.f.S.k = 5";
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
            merged(&["values.self.f.k = 1"]).is_err(),
            "nowhere to put it"
        );
        assert!(
            merged(&["settings.f = { path = 'a.cfg', format = 'ini' }\nvalues.self.f.S.k = 5"])
                .is_err(),
            "same file, other value"
        );
        assert!(
            merged(&["requires.x = 'github:t/p0'\nvalues.x.g.k = 1"]).is_err(),
            "no such file"
        );
        Ok(())
    }

    #[test]
    fn mods_set_the_games_values() -> Result<()> {
        let read = |mods: &[&str]| -> Result<Vec<String>> {
            let game = "description = ''\ngame.steam = 1
                        settings.engine = { path = 'e.ini', format = 'ini' }
                        settings.input = { path = 'i.ini', format = 'ini' }";
            let mut packages = Packages::new();
            for (i, text) in std::iter::once(&game).chain(mods).enumerate() {
                let origin = Origin::Local("".into());
                let manifest = toml::from_str(text)?;
                packages.insert(
                    format!("github:t/p{i}").try_into()?,
                    Package { origin, manifest },
                );
            }
            let all = merge(&packages, None)?;
            Ok(all
                .iter()
                .flat_map(|(dest, values)| values.values().map(move |v| format!("{dest} {v}")))
                .collect())
        };
        let head = "description = ''\ngame = 'github:t/p0'\nplatform.any = {}";
        let one = format!("{head}\nvalues.game = {{ engine.S.k = 1, input.k = 2 }}");
        let two = format!("{head}\nvalues.game.engine.S.k = 3");
        let set = format!("{two}\nrequires.x = 'github:t/p1'");
        assert_eq!(read(&[&one])?, ["e.ini 1", "i.ini 2"]);
        assert!(read(&[&one, &two]).is_err(), "mods disagree");
        assert_eq!(read(&[&one, &set])?, ["e.ini 3", "i.ini 2"]);
        Ok(())
    }
}
