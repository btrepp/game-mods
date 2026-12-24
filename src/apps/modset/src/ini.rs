//! Changes values in ini-style text and leaves everything else as it was.

use anyhow::{Result, bail};

/// The text with `key` set, and its old value: `None` if it wasn't there. Section `""` is
/// the part before any `[section]`.
pub fn set(text: &str, section: &str, key: &str, value: &str) -> Result<(String, Option<String>)> {
    check(section, key, value)?;
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    let found = find(&lines, section, key);
    let (at, line, old) = match found {
        Found::Key {
            at,
            prefix,
            value: old,
        } => {
            lines.remove(at);
            (at, format!("{prefix}{value}{newline}"), Some(old))
        }
        Found::Section { end } => (
            end,
            format!("{key}{}{value}{newline}", equals(&lines)),
            None,
        ),
        Found::Nothing => {
            let gap = if lines.is_empty() { "" } else { newline };
            let line = format!(
                "{gap}[{section}]{newline}{key}{}{value}{newline}",
                equals(&lines)
            );
            (lines.len(), line, None)
        }
    };
    if let Some(before) = at
        .checked_sub(1)
        .and_then(|i| lines.get_mut(i))
        .filter(|l| !l.ends_with('\n'))
    {
        before.push_str(newline);
    }
    lines.insert(at, line);
    Ok((lines.concat(), old))
}

/// The text without `key`, if it's set to `value`; or with its value from before.
pub fn restore(
    text: &str,
    section: &str,
    key: &str,
    value: &str,
    was: Option<&str>,
) -> Result<Option<String>> {
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    match (find(&lines, section, key), was) {
        (Found::Key { value: now, .. }, Some(was)) if now == value => {
            Ok(Some(set(text, section, key, was)?.0))
        }
        (Found::Key { at, value: now, .. }, None) if now == value => {
            lines.remove(at);
            drop_empty_section(&mut lines, at);
            Ok(Some(lines.concat()))
        }
        (Found::Key { .. } | Found::Section { .. } | Found::Nothing, _) => Ok(None),
    }
}

/// Takes out the heading just before `at` if nothing is left under it, and the blank line that `set`
/// puts above one.
fn drop_empty_section(lines: &mut Vec<String>, at: usize) {
    let is_heading = |line: &String| line.trim().starts_with('[') && line.trim().ends_with(']');
    let is_blank = |line: &String| line.trim().is_empty();
    let next = lines.iter().skip(at).find(|line| !is_blank(line));
    let Some(heading) = at.checked_sub(1) else {
        return;
    };
    if next.is_some_and(|line| !is_heading(line)) || !lines.get(heading).is_some_and(is_heading) {
        return;
    }
    lines.remove(heading);
    if let Some(gap) = heading.checked_sub(1)
        && lines.get(gap).is_some_and(is_blank)
    {
        lines.remove(gap);
    }
}

enum Found {
    /// `prefix` is the line up to its value.
    Key {
        at: usize,
        prefix: String,
        value: String,
    },
    /// `end` is just after the section's last line that isn't blank.
    Section {
        end: usize,
    },
    Nothing,
}

fn find(lines: &[String], section: &str, key: &str) -> Found {
    let mut current = "";
    let mut end = section.is_empty().then_some(0);
    for (at, line) in lines.iter().enumerate() {
        let text = line.trim_start_matches('\u{feff}').trim();
        if let Some(name) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            current = name;
        }
        if current != section || text.is_empty() {
            continue;
        }
        end = Some(at.saturating_add(1));
        if let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            let indent: String = value
                .chars()
                .take_while(|c| matches!(c, ' ' | '\t'))
                .collect();
            return Found::Key {
                at,
                prefix: format!("{name}={indent}"),
                value: value.trim().to_owned(),
            };
        }
    }
    end.map_or(Found::Nothing, |end| Found::Section { end })
}

/// How this file writes `=`: Unreal's are tight, most others are spaced.
fn equals(lines: &[String]) -> &'static str {
    let setting = |line: &&String| line.contains('=') && !line.trim_start().starts_with(['#', ';']);
    match lines.iter().find(setting) {
        Some(line) if line.contains(" =") => " = ",
        Some(_) | None => "=", // the one every reader takes
    }
}

/// Refuses names that wouldn't read back as themselves.
fn check(section: &str, key: &str, value: &str) -> Result<()> {
    let multiline = [section, key, value]
        .iter()
        .any(|text| text.contains(['\n', '\r']));
    let bad_key = key.trim() != key
        || key.is_empty()
        || key.contains('=')
        || key.starts_with(['#', ';', '[']);
    if multiline || bad_key || section.contains(['[', ']']) || value.trim() != value {
        bail!("can't write setting [{section}] {key:?} = {value:?} in an ini file");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str =
        "## About\n\n[Logging]\n\n# LogIt = no\nLogIt = true\nLevel = Info\n\n[Other]\nLogIt=1";

    fn change(text: &str, section: &str, key: &str, value: &str) -> Result<String> {
        Ok(set(text, section, key, value)?.0)
    }

    #[test]
    fn changes_only_that_line() -> Result<()> {
        let (text, old) = set(FILE, "Logging", "LogIt", "false")?;
        assert_eq!(text, FILE.replace("\nLogIt = true", "\nLogIt = false"));
        assert_eq!(old.as_deref(), Some("true"));
        assert_eq!(
            change(FILE, "Other", "LogIt", "2")?,
            FILE.replace("LogIt=1", "LogIt=2\n")
        );
        Ok(())
    }

    #[test]
    fn adds_what_is_missing() -> Result<()> {
        assert_eq!(
            change(FILE, "Logging", "New", "x")?,
            FILE.replace("Info\n", "Info\nNew = x\n")
        );
        assert_eq!(
            change(FILE, "Other", "New", "x")?,
            format!("{FILE}\nNew = x\n")
        );
        assert_eq!(
            change("[A]\r\nk=1\r\n", "B", "n", "2")?,
            "[A]\r\nk=1\r\n\r\n[B]\r\nn=2\r\n"
        );
        assert_eq!(change("", "A", "k", "1")?, "[A]\nk=1\n");
        assert_eq!(
            change("[A]\nk = 1\n", "", "top", "1")?,
            "top = 1\n[A]\nk = 1\n"
        );
        Ok(())
    }

    #[test]
    fn setting_twice_changes_nothing() -> Result<()> {
        for (section, key) in [
            ("Logging", "LogIt"),
            ("Logging", "New"),
            ("New", "New"),
            ("", "New"),
        ] {
            let once = change(FILE, section, key, "v")?;
            assert_eq!(change(&once, section, key, "v")?, once, "{section} {key}");
        }
        Ok(())
    }

    #[test]
    fn refuses_what_would_not_read_back() {
        for (section, key, value) in [
            ("a]", "k", "v"),
            ("a", "k=x", "v"),
            ("a", "#k", "v"),
            ("a", "k", "v\n[b]"),
        ] {
            assert!(set("", section, key, value).is_err());
        }
    }

    #[test]
    fn restores_only_its_own_value() -> Result<()> {
        let set = change(FILE, "Logging", "LogIt", "false")?;
        assert_eq!(
            restore(&set, "Logging", "LogIt", "false", Some("true"))?.as_deref(),
            Some(FILE)
        );
        assert_eq!(
            restore(&set, "Logging", "LogIt", "maybe", Some("true"))?,
            None
        );
        let added = change(FILE, "Logging", "New", "x")?;
        assert_eq!(
            restore(&added, "Logging", "New", "x", None)?.as_deref(),
            Some(FILE)
        );
        assert_eq!(restore(FILE, "Logging", "New", "x", None)?, None);
        Ok(())
    }

    #[test]
    fn takes_out_the_section_it_added() -> Result<()> {
        for text in ["[A]\r\nk=1\r\n", "[A]\nk = 1\n", ""] {
            let added = change(text, "B", "n", "2")?;
            assert_eq!(restore(&added, "B", "n", "2", None)?.as_deref(), Some(text));
        }
        // Not one with something else in it.
        for text in ["[B]\n; mine\n", "[B]\nm=1\n"] {
            let added = change(text, "B", "n", "2")?;
            assert_eq!(restore(&added, "B", "n", "2", None)?.as_deref(), Some(text));
        }
        assert_eq!(
            restore("[B]\nn=2\n; mine\n", "B", "n", "2", None)?.as_deref(),
            Some("[B]\n; mine\n")
        );
        Ok(())
    }
}
