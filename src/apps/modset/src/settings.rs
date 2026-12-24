//! Values that packages set in settings files.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::content::{self, Content};
use crate::dest::{self, Dest};
use crate::digest;
use crate::format::{self, Format};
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

/// As written, by the file's name: `key = value`, or tables of them.
pub type Asked = BTreeMap<String, BTreeMap<String, Entry>>;

/// The tables it's in, then its own name.
pub type Path = Vec<String>;

/// A file's name, and what to set in it.
type At = (String, Path);

/// What to set in one file, written the way that file does it.
#[derive(Clone, Debug)]
pub struct Values {
    pub format: Format,
    pub values: BTreeMap<Path, String>,
}

/// Everything to set, by file.
pub type Fixed = BTreeMap<Dest, Values>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Value(Value),
    Table(BTreeMap<String, Entry>),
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
    pub path: Path,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |value: &Option<String>| value.clone().unwrap_or_else(|| "not set".to_owned());
        let (from, to) = (shown(&self.from), shown(&self.to));
        write!(f, "{}: {from} -> {to}", name(&self.path))
    }
}

/// Like `[section] key`.
fn name(path: &[String]) -> String {
    match path.split_last() {
        Some((key, tables)) if !tables.is_empty() => format!("[{}] {key}", tables.join(".")),
        Some((key, _)) => key.clone(),
        None => String::new(),
    }
}

/// The file with its settings made, and what changed.
pub fn apply(file: &Values, before: &[u8]) -> Result<(Vec<u8>, Vec<Change>)> {
    let mut text = text(before)?;
    let mut changes = Vec::new();
    for (path, value) in &file.values {
        let (after, from) = format::set(file.format, &text, path, value)?;
        if from.as_ref() != Some(value) {
            text = after;
            changes.push(Change {
                path: path.clone(),
                from,
                to: Some(value.clone()),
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
        format,
        path,
        value,
        was,
        ..
    } in settings
    {
        if let Some(after) = format::restore(*format, &text, path, value, was.as_deref())? {
            text = after;
            changes.push(Change {
                path: path.clone(),
                from: Some(value.clone()),
                to: was.clone(),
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
        for ((name, path), value) in values(id, package, packages)? {
            let SettingsFile { path: file, format } = file(id, &package.manifest, &name)?;
            let dest = dest::resolve(file, exe_dir).with_context(|| format!("package {id}"))?;
            let value = format::write(*format, &value)?;
            let file = all.entry(dest.clone()).or_insert_with(|| Values {
                format: *format,
                values: BTreeMap::new(),
            });
            if file.format != *format {
                bail!("{id} and another package don't agree on the format of {dest}");
            }
            let before = file.values.insert(path.clone(), value.clone());
            if before.is_some_and(|before| before != value) {
                let name = self::name(&path);
                bail!(
                    "{id} and another package disagree on {name} in {dest}; to pick one, require both in your set and give both the same value there"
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
            let (file, path) = at;
            let name = name(&path);
            bail!(
                "{first} and {by} disagree on {name} in {id}'s {file}; to pick one, give it a value in your set"
            );
        }
        values.insert(at, value.clone());
    }
    Ok(values)
}

fn flat(asked: &Asked) -> BTreeMap<At, Value> {
    let mut all = BTreeMap::new();
    let mut todo: Vec<(&String, Path, &BTreeMap<String, Entry>)> = asked
        .iter()
        .map(|(file, entries)| (file, Path::new(), entries))
        .collect();
    while let Some((file, tables, entries)) = todo.pop() {
        for (name, entry) in entries {
            let mut path = tables.clone();
            path.push(name.clone());
            match entry {
                Entry::Value(value) => {
                    all.insert((file.clone(), path), value.clone());
                }
                Entry::Table(entries) => todo.push((file, path, entries)),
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
            content: Content::Here(Vec::new()),
        });
        let before = content::into_bytes(entry.content.clone())?;
        let after = apply(file, &before)
            .with_context(|| format!("settings for {path}"))?
            .0;
        entry.sha256 = digest::of(&after);
        entry.content = Content::Here(after);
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
    use crate::definition::{File, tests::alone};
    use crate::manifest::Origin;

    #[test]
    fn reads_sections_and_plain_values() -> Result<()> {
        let asked = toml::from_str("[f]\ntop = 1.0\n[f.Logging]\nOn = false\nLevel = 'All'")?;
        let values = flat(&asked)
            .into_iter()
            .map(|((_, path), value)| Ok((path, format::write(Format::Ini, &value)?)))
            .collect::<Result<_>>()?;
        let file = Values {
            format: Format::Ini,
            values,
        };
        let (text, changes) = apply(&file, b"[Logging]\nOn = true\nLevel = All\n")?;
        assert_eq!(
            String::from_utf8(text)?,
            "top = 1.0\n[Logging]\nOn = false\nLevel = All\n"
        );
        let changes: Vec<String> = changes.iter().map(ToString::to_string).collect();
        assert_eq!(
            changes,
            ["[Logging] On: true -> false", "top: not set -> 1.0"]
        );
        Ok(())
    }

    /// The loader's `k`, with these packages.
    fn merged(others: &[&str]) -> Result<Option<String>> {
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
        Ok(all
            .values()
            .flat_map(|file| file.values.values())
            .next()
            .cloned())
    }

    #[test]
    fn overrides_in_order() -> Result<()> {
        let one = "requires.x = 'github:t/p0'\nvalues.x.f.S.k = 1";
        let two = "requires.y = 'github:t/p0'\nvalues.y.f.S.k = 2";
        assert_eq!(merged(&[])?, Some("0".to_owned()), "its own");
        assert_eq!(
            merged(&["requires.x = 'github:t/p0'"])?,
            Some("0".to_owned())
        );
        assert_eq!(
            merged(&[one, one])?,
            Some("1".to_owned()),
            "a mod that requires it"
        );
        assert!(merged(&[one, two]).is_err(), "mods disagree");
        let pack = "requires = { x = 'github:t/p0', a = 'github:t/p1', b = 'github:t/p2' }
                    values.x.f.S.k = 4";
        let outer = "requires = { pack = 'github:t/p3', x = 'github:t/p0' }\nvalues.x.f.S.k = 5";
        let around = "requires.pack = 'github:t/p3'";
        assert_eq!(
            merged(&[one, two, pack])?,
            Some("4".to_owned()),
            "a set of them settles it"
        );
        assert_eq!(
            merged(&[one, two, pack, around, outer])?,
            Some("5".to_owned()),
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
            let game = "description = ''\nsteam = 1
                        settings.engine = { path = 'e.ini', format = 'ini' }
                        settings.input = { path = 'i.ini', format = 'ini' }";
            let mut packages = Packages::new();
            for (i, text) in std::iter::once(&game).chain(mods).enumerate() {
                let origin = Origin::Local("".into());
                let file = if i == 0 { File::Game } else { File::Mod };
                let manifest = alone(file, text)?;
                packages.insert(
                    format!("github:t/p{i}").try_into()?,
                    Package { origin, manifest },
                );
            }
            let all = merge(&packages, None)?;
            Ok(all
                .iter()
                .flat_map(|(dest, file)| file.values.values().map(move |v| format!("{dest} {v}")))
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
