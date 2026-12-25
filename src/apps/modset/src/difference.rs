//! What changed in a file, to show to the player. Any file: it only looks at lines.

use crate::content::{self, BIG, Content};
use anyhow::Result;
use std::collections::BTreeMap;

/// Of a longer line, only the start is shown.
const WIDTH: usize = 120;
const MOST: usize = 40;

/// The lines that went, then the ones that came. Only for files that differ.
pub fn lines(before: &Content, after: &Content) -> Result<Vec<String>> {
    let other = || vec!["  something else than words".to_owned()];
    let (Some(before), Some(after)) = (text(before)?, text(after)?) else {
        return Ok(other());
    };
    let went = only_in(&before, &after).map(|line| format!("  - {line}"));
    let came = only_in(&after, &before).map(|line| format!("  + {line}"));
    let mut all: Vec<String> = went.chain(came).collect();
    if let Some(more) = all.len().checked_sub(MOST).filter(|more| *more > 0) {
        all.truncate(MOST);
        all.push(format!("  and {more} more"));
    }
    if all.is_empty() {
        return Ok(other());
    }
    Ok(all)
}

fn text(content: &Content) -> Result<Option<String>> {
    if content::size(content)? > BIG {
        return Ok(None);
    }
    Ok(String::from_utf8(content::into_bytes(content.clone())?).ok())
}

fn only_in<'a>(text: &'a str, other: &str) -> impl Iterator<Item = String> + use<'a> {
    let mut there: BTreeMap<String, usize> = BTreeMap::new();
    for line in other.lines() {
        let count = there.entry(line.trim().to_owned()).or_default();
        *count = count.saturating_add(1);
    }
    let mut lines = Vec::new();
    for line in text.lines().map(str::trim) {
        match there.get_mut(line).filter(|count| **count > 0) {
            Some(count) => *count = count.saturating_sub(1),
            None if line.is_empty() => {}
            None => lines.push(shown(line)),
        }
    }
    lines.into_iter()
}

fn shown(line: &str) -> String {
    let mut chars = line.chars().filter(|c| !c.is_control());
    let start: String = chars.by_ref().take(WIDTH).collect();
    match chars.next() {
        Some(_) => format!("{start}…"),
        None => start,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_went_and_came() -> Result<()> {
        let of = |a: &[u8], b: &[u8]| lines(&Content::Here(a.to_vec()), &Content::Here(b.to_vec()));
        assert_eq!(of(b"a\r\nb\nb\n", b"a\nb\n\nc")?, ["  - b", "  + c"]);
        assert_eq!(
            of(b"a\nb", b"b\na\n")?,
            ["  something else than words"],
            "only moved"
        );
        assert_eq!(of(b"\xff", b"a")?, ["  something else than words"]);
        assert_eq!(of(b"", "x\n".repeat(50).as_bytes())?.len(), 41);
        Ok(())
    }
}
