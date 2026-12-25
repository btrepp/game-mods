//! Setting values by name, for any format of text that has those. A request is the values as they're in the
//! mod's TOML, in JSON. The rest of the file stays as it is.

use crate::files::{Files, Input, text};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
pub use serde_json::Value;

/// What's different for each format.
pub trait Format {
    /// The value as it's written in the file.
    fn write(value: &Value) -> Result<String>;
    /// The text with the value at `path` set, and its old one: `None` if it wasn't there.
    fn set(text: &str, path: &[String], value: &str) -> Result<(String, Option<String>)>;
    /// The text with the value at `path` as it was before, or `None` if it isn't `value` any more.
    fn restore(
        text: &str,
        path: &[String],
        value: &str,
        was: Option<&str>,
    ) -> Result<Option<String>>;
}

/// One value that was changed.
#[derive(Deserialize, Serialize)]
struct Change {
    /// The groups it's in, then its own name.
    path: Vec<String>,
    value: String,
    /// Its value before, if it was there.
    was: Option<String>,
}

pub fn edit<F: Format>(files: &mut impl Files) -> Result<()> {
    let request = text(files, Input::Request)?;
    let request = serde_json::from_str(&request).context("those aren't values")?;
    let mut text = text(files, Input::File)?;
    let mut changes = Vec::new();
    for (path, value) in all(request) {
        let value = F::write(&value).with_context(|| path.join("."))?;
        let (after, was) = F::set(&text, &path, &value)?;
        if was.as_ref() != Some(&value) {
            text = after;
            changes.push(Change { path, value, was });
        }
    }
    files.write(text.as_bytes());
    if !changes.is_empty() {
        files.note(&serde_json::to_string(&changes)?);
    }
    Ok(())
}

/// Leaves values that were changed since.
pub fn undo<F: Format>(files: &mut impl Files) -> Result<()> {
    let changes: Vec<Change> = serde_json::from_str(&text(files, Input::Request)?)?;
    let mut text = text(files, Input::File)?;
    for Change { path, value, was } in changes.iter().rev() {
        if let Some(after) = F::restore(&text, path, value, was.as_deref())? {
            text = after;
        }
    }
    files.write(text.as_bytes());
    Ok(())
}

/// Each value that isn't a group of others, with its path.
fn all(request: Value) -> Vec<(Vec<String>, Value)> {
    let mut all = Vec::new();
    let mut todo = vec![(Vec::new(), request)];
    while let Some((path, value)) = todo.pop() {
        let Value::Object(group) = value else {
            all.push((path, value));
            continue;
        };
        // The last goes first, so this keeps them in order.
        for (name, value) in group.into_iter().rev() {
            let path = path.iter().cloned().chain([name]).collect();
            todo.push((path, value));
        }
    }
    all
}
