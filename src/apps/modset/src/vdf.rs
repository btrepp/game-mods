//! Steam's own text files: `"key"  "value"` lines, and `"name"` with `{` and `}` around more.

use anyhow::{Context, Result, bail};

#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// Counting from 0.
    pub line: usize,
    /// The blocks it's in, outermost first.
    pub within: Vec<String>,
    pub what: What,
}

#[derive(Debug, PartialEq, Eq)]
pub enum What {
    Value(String, String),
    /// The `}` of the innermost block in `within`.
    End,
}

/// Fails on anything it doesn't know, so that a file it could spoil is never edited.
pub fn read(text: &str) -> Result<Vec<Entry>> {
    let (mut entries, mut within) = (Vec::new(), Vec::new());
    let mut name = None;
    for (line, content) in text.lines().enumerate() {
        let content = content.trim();
        let odd = || format!("line {line} isn't like Steam writes them");
        match (content, name.take()) {
            ("", None) => {}
            ("{", Some(block)) => within.push(block),
            ("}", None) if !within.is_empty() => {
                entries.push(Entry {
                    line,
                    within: within.clone(),
                    what: What::End,
                });
                within.pop();
            }
            (_, None) => {
                let (key, rest) = quoted(content).with_context(odd)?;
                if rest.is_empty() {
                    name = Some(key);
                    continue;
                }
                let (value, rest) = quoted(rest).with_context(odd)?;
                if !rest.is_empty() {
                    bail!(odd());
                }
                entries.push(Entry {
                    line,
                    within: within.clone(),
                    what: What::Value(key, value),
                });
            }
            (_, Some(_)) => bail!(odd()),
        }
    }
    if name.is_some() || !within.is_empty() {
        bail!("it ends too early");
    }
    Ok(entries)
}

/// The string at the start, and what's after it.
fn quoted(text: &str) -> Option<(String, &str)> {
    let mut chars = text.strip_prefix('"')?.char_indices();
    let mut value = String::new();
    let inside = text.strip_prefix('"')?;
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => {
                let rest = inside.get(at..)?.strip_prefix('"')?;
                return Some((value, rest.trim_start()));
            }
            '\\' => match chars.next()?.1 {
                'n' => value.push('\n'),
                't' => value.push('\t'),
                other => value.push(other),
            },
            c => value.push(c),
        }
    }
    None
}

pub fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', r"\\").replace('"', r#"\""#))
}

/// Steam isn't consistent about capitals in names.
pub fn is_within(entry: &Entry, path: &[&str]) -> bool {
    entry.within.len() == path.len()
        && entry
            .within
            .iter()
            .zip(path)
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_steam_writes() -> Result<()> {
        let entries = read("\"a\"\n{\n\t\"b\"\t\t\"x \\\"y\\\" \\\\z\"\n}\n")?;
        let value = What::Value("b".into(), r#"x "y" \z"#.into());
        assert_eq!(entries.first().map(|e| &e.what), Some(&value));
        assert_eq!(quote(r#"x "y" \z"#), r#""x \"y\" \\z""#);
        for bad in [
            "\"a\"\n{",
            "}",
            "x",
            "\"a\" \"b\" \"c\"",
            "\"a\"\n\"b\" \"c\"",
            "\"a",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
