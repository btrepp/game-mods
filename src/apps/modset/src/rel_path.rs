//! A path inside a game folder or archive.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: `/`-separated plain names (no `..`, absolute paths, drives or backslashes), so
/// joining it to a folder stays in that folder. Empty is the folder itself, written `.`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct RelPath(String);

impl RelPath {
    /// The folder itself.
    pub fn folder() -> Self {
        Self(String::new())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RelPath {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        if text == "." {
            return Ok(Self(String::new()));
        }
        let plain =
            |part: &str| !matches!(part, "" | "." | "..") && !part.contains(['\\', ':', '\0']);
        if text.split('/').all(plain) {
            Ok(Self(text))
        } else {
            bail!("unsafe path {text:?}")
        }
    }
}

impl From<RelPath> for String {
    fn from(path: RelPath) -> Self {
        if path.0.is_empty() {
            ".".to_owned()
        } else {
            path.0
        }
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_empty() { "." } else { &self.0 })
    }
}

/// The same for names that only differ in letter case, which are the same file to Windows.
pub fn fold(text: &str) -> String {
    text.to_lowercase()
}

/// Whether it's that folder, or something in it.
pub fn is_in(path: &RelPath, folder: &RelPath) -> bool {
    let (path, folder) = (fold(path.as_str()), fold(folder.as_str()));
    let rest = path.strip_prefix(&folder);
    rest.is_some_and(|rest| folder.is_empty() || rest.is_empty() || rest.starts_with('/'))
}

/// Where `path` lands when `from` is copied to `to`, or `None` if it isn't under `from`.
pub fn relocate(path: &RelPath, from: &RelPath, to: &RelPath) -> Option<RelPath> {
    let rest = if from.0.is_empty() {
        path.as_str()
    } else {
        let rest = path.0.strip_prefix(&from.0)?;
        if rest.is_empty() {
            ""
        } else {
            rest.strip_prefix('/')?
        }
    };
    Some(RelPath(match (to.as_str(), rest) {
        (to, "") => to.to_owned(),
        ("", rest) => rest.to_owned(),
        (to, rest) => format!("{to}/{rest}"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<RelPath> {
        RelPath::try_from(s.to_owned())
    }

    #[test]
    fn refuses_paths_that_leave_the_folder() {
        for bad in ["", "/etc", "../x", "a/../b", "a//b", "a/", "C:/x", "a\\b"] {
            assert!(p(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn knows_what_is_in_a_folder() -> Result<()> {
        assert!(is_in(&p("a/B/c")?, &p("A/b")?));
        assert!(is_in(&p("a")?, &p("a")?));
        assert!(is_in(&p("a")?, &p(".")?));
        assert!(!is_in(&p("ab")?, &p("a")?));
        Ok(())
    }

    #[test]
    fn relocates_files_and_folders() -> Result<()> {
        assert_eq!(relocate(&p("a/b")?, &p(".")?, &p(".")?), Some(p("a/b")?));
        assert_eq!(relocate(&p("a/b")?, &p("a")?, &p("c")?), Some(p("c/b")?));
        assert_eq!(relocate(&p("a/b")?, &p("a/b")?, &p("c")?), Some(p("c")?));
        assert_eq!(relocate(&p("ab/c")?, &p("a")?, &p("c")?), None);
        Ok(())
    }
}
