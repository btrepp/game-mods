//! Settings the player's list fixes in ini-style files.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::digest;
use crate::ini;
use crate::rel_path::RelPath;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

/// By file, then `key = value`, or `[section]` tables of them.
pub type Settings = BTreeMap<RelPath, File>;
pub type File = BTreeMap<String, Entry>;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Value(Value),
    Section(BTreeMap<String, Value>),
}

#[derive(Deserialize)]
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

/// The file with its settings made, and a line about each one that changed.
pub fn apply(file: &File, before: &[u8]) -> Result<(Vec<u8>, Vec<String>)> {
    let mut text = std::str::from_utf8(before)
        .context("it isn't UTF-8 text")?
        .to_owned();
    let mut changes = Vec::new();
    for (section, key, value) in flat(file) {
        let value = value.to_string();
        let (after, old) = ini::set(&text, section, key, &value)?;
        let old = old.as_deref();
        if old != Some(value.as_str()) {
            text = after;
            changes.push(format!(
                "[{section}] {key}: {} -> {value}",
                old.unwrap_or("not set")
            ));
        }
    }
    Ok((text.into_bytes(), changes))
}

fn flat(file: &File) -> Vec<(&str, &str, &Value)> {
    let mut all = Vec::new();
    for (name, entry) in file {
        match entry {
            Entry::Value(value) => all.push(("", name.as_str(), value)),
            Entry::Section(keys) => {
                all.extend(
                    keys.iter()
                        .map(|(key, value)| (name.as_str(), key.as_str(), value)),
                );
            }
        }
    }
    all
}

/// Makes the settings in the files about to be installed, adding files that no package has.
pub fn overlay(settings: &Settings, wanted: &mut WantedFiles) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sections_and_plain_values() -> Result<()> {
        let file: File = toml::from_str("top = 1.0\n[Logging]\nOn = false\nLevel = \"All\"")?;
        let (text, changes) = apply(&file, b"[Logging]\nOn = true\nLevel = All\n")?;
        assert_eq!(
            String::from_utf8(text)?,
            "top = 1.0\n[Logging]\nOn = false\nLevel = All\n"
        );
        assert_eq!(
            changes,
            ["[Logging] On: true -> false", "[] top: not set -> 1.0"]
        );
        Ok(())
    }
}
