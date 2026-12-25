//! What modset asks for, in terms of a JSON file.

use crate::json;
use anyhow::{Result, bail};
use modset_tool::values::{Format, Value};

pub struct Json;

impl Format for Json {
    fn write(value: &Value) -> Result<String> {
        match value {
            Value::String(_) | Value::Bool(_) | Value::Number(_) => Ok(value.to_string()),
            Value::Null | Value::Array(_) | Value::Object(_) => {
                bail!("only text, numbers, true and false can be set")
            }
        }
    }

    fn set(text: &str, path: &[String], value: &str) -> Result<(String, Option<String>)> {
        json::set(text, path, value)
    }

    fn restore(
        text: &str,
        path: &[String],
        value: &str,
        was: Option<&str>,
    ) -> Result<Option<String>> {
        json::restore(text, path, value, was)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modset_tool::{memory, values};

    #[test]
    fn sets_values_and_takes_them_back() -> Result<()> {
        let file = "{\n  \"mods\": {\n    \"A\": {\"on\": false}\n  }\n}\n";
        let request = r#"{"mods": {"A": {"on": true}, "B": {"name": "b\"c"}}}"#;
        let mut files = memory(&[("file", file.as_bytes()), ("args", request.as_bytes())]);
        values::edit::<Json>(&mut files)?;
        let made = String::from_utf8(files.made)?;
        assert!(made.contains(r#""A": {"on": true}"#), "{made}");
        assert!(made.contains(r#""B": {"name": "b\"c"}"#), "{made}");
        let mut undone = memory(&[("file", made.as_bytes()), ("note", files.note.as_bytes())]);
        values::undo::<Json>(&mut undone)?;
        assert_eq!(String::from_utf8(undone.made)?, file);
        Ok(())
    }
}
