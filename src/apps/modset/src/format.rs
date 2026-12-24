//! What kinds of settings files there are, and how to change a value in each.

use crate::ini;
use crate::json;
use crate::settings::Value;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// `key = value` lines, and `[section]` headings.
    Ini,
    Json,
}

/// The value as it's written in the file.
pub fn write(format: Format, value: &Value) -> Result<String> {
    match (format, value) {
        (Format::Json, Value::Text(text)) => Ok(serde_json::to_string(text)?),
        (Format::Json, Value::Decimal(v)) if !v.is_finite() => bail!("JSON has no {v}"),
        (Format::Ini | Format::Json, _) => Ok(value.to_string()),
    }
}

/// The text with the value at `path` set, and its old one: `None` if it wasn't there.
pub fn set(
    format: Format,
    text: &str,
    path: &[String],
    value: &str,
) -> Result<(String, Option<String>)> {
    match format {
        Format::Json => json::set(text, path, value),
        Format::Ini => {
            let (section, key) = in_ini(path)?;
            ini::set(text, section, key, value)
        }
    }
}

/// The text with the value at `path` as it was before, or `None` if it isn't `value` any more.
pub fn restore(
    format: Format,
    text: &str,
    path: &[String],
    value: &str,
    was: Option<&str>,
) -> Result<Option<String>> {
    match format {
        Format::Json => json::restore(text, path, value, was),
        Format::Ini => {
            let (section, key) = in_ini(path)?;
            ini::restore(text, section, key, value, was)
        }
    }
}

/// Its section, or `""` for none, and its key.
fn in_ini(path: &[String]) -> Result<(&str, &str)> {
    match path {
        [key] => Ok(("", key)),
        [section, key] => Ok((section, key)),
        _ => bail!(
            "{} is too deep: an ini file only has keys in sections. If the section's name has a dot, put it in quotes",
            path.join(".")
        ),
    }
}
