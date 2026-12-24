//! Changes to the player's files that they asked for on the command line.

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use std::io::ErrorKind;
use std::path::Path;
use toml_edit::DocumentMut;

/// Makes the file if there isn't one yet. `T` is what it has to be afterwards.
pub fn file<T: DeserializeOwned>(
    file: &Path,
    change: impl Fn(&mut DocumentMut) -> Result<()>,
) -> Result<()> {
    let text = match std::fs::read_to_string(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        read => read.with_context(|| format!("reading {}", file.display()))?,
    };
    let after = text_of::<T>(&text, change).with_context(|| format!("in {}", file.display()))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, after).with_context(|| format!("writing {}", file.display()))
}

/// Keeps everything else as it was, comments too.
pub fn text_of<T: DeserializeOwned>(
    text: &str,
    change: impl Fn(&mut DocumentMut) -> Result<()>,
) -> Result<String> {
    let mut file: DocumentMut = text.parse()?;
    change(&mut file)?;
    let text = file.to_string();
    toml::from_str::<T>(&text)?;
    Ok(text)
}
