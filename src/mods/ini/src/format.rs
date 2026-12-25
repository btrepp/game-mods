//! What modset asks for, in terms of an ini file.

use crate::ini;
use anyhow::{Result, bail};
use modset_tool::values::{Format, Value};

/// `key = value` lines, and `[section]` headings.
pub struct Ini;

impl Format for Ini {
    fn write(value: &Value) -> Result<String> {
        match value {
            Value::String(text) => Ok(text.clone()),
            Value::Bool(_) | Value::Number(_) => Ok(value.to_string()),
            Value::Null | Value::Array(_) | Value::Object(_) => {
                bail!("an ini file can only have text, numbers, true and false")
            }
        }
    }

    fn set(text: &str, path: &[String], value: &str) -> Result<(String, Option<String>)> {
        let (section, key) = place(path)?;
        ini::set(text, section, key, value)
    }

    fn restore(
        text: &str,
        path: &[String],
        value: &str,
        was: Option<&str>,
    ) -> Result<Option<String>> {
        let (section, key) = place(path)?;
        ini::restore(text, section, key, value, was)
    }
}

/// Its section, or `""` for none, and its key.
fn place(path: &[String]) -> Result<(&str, &str)> {
    match path {
        [key] => Ok(("", key)),
        [section, key] => Ok((section, key)),
        _ => bail!(
            "{:?} isn't a key in a section, which is all an ini file has. If the section's name has a dot, put it in quotes",
            path.join(".")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modset_tool::{memory, values};

    #[test]
    fn sets_values_and_takes_them_back() -> Result<()> {
        let file = "[Logging]\nOn = true\nLevel = All\n";
        let request = r#"{"Logging": {"Level": "All", "On": false}, "top": 1.0}"#;
        let mut files = memory(&[("file", file.as_bytes()), ("args", request.as_bytes())]);
        values::edit::<Ini>(&mut files)?;
        let made = String::from_utf8(files.made)?;
        assert_eq!(made, "top = 1.0\n[Logging]\nOn = false\nLevel = All\n");
        let undo = |text: &str| -> Result<String> {
            let mut undone = memory(&[("file", text.as_bytes()), ("note", files.note.as_bytes())]);
            values::undo::<Ini>(&mut undone)?;
            Ok(String::from_utf8(undone.made)?)
        };
        assert_eq!(undo(&made)?, file);
        let changed = made.replace("1.0", "2.0");
        assert_eq!(undo(&changed)?, format!("top = 2.0\n{file}"));
        // Doing it again changes nothing, down to the end of the last line.
        let text = "[Logging]\nLevel=All\nOn=false\n[X]\ntop=1.0";
        let mut again = memory(&[
            ("file", text.as_bytes()),
            ("args", br#"{"X": {"top": 1.0}}"#),
        ]);
        values::edit::<Ini>(&mut again)?;
        assert_eq!((again.made, again.note), (text.into(), String::new()));
        Ok(())
    }

    #[test]
    fn refuses_what_an_ini_file_cant_have() {
        for request in [r#"{"a": {"b": {"c": 1}}}"#, r#"{"a": [1]}"#, "3", "x"] {
            let mut files = memory(&[("file", b""), ("args", request.as_bytes())]);
            assert!(values::edit::<Ini>(&mut files).is_err(), "{request}");
        }
    }
}
