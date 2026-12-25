//! When a version came out, to tell which of two is newer.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Invariant: like `2026-12-25T13:46:22Z`, so that the order of the text is that of time.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(String);

impl TryFrom<String> for Moment {
    type Error = anyhow::Error;
    fn try_from(text: String) -> Result<Self> {
        let fits = |(is, like): (char, char)| match like {
            '0' => is.is_ascii_digit(),
            _ => is == like,
        };
        let like = "0000-00-00T00:00:00Z";
        if text.len() == like.len() && text.chars().zip(like.chars()).all(fits) {
            Ok(Self(text))
        } else {
            bail!("{text:?} isn't a time like 2026-12-25T13:46:22Z")
        }
    }
}

impl From<Moment> for String {
    fn from(moment: Moment) -> Self {
        moment.0
    }
}

impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// From what git and Unix count: seconds since 1970, without leap seconds.
pub fn of_unix(seconds: u64) -> Result<Moment> {
    let time = seconds % 86_400;
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    let (year, month, day) = date(seconds / 86_400).context("it's too far off")?;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z").try_into()
}

/// The date that's this many days after 1970-01-01.
fn date(mut days: u64) -> Option<(u64, u64, u64)> {
    let mut year = 1970_u64;
    loop {
        let long = if is_leap(year) { 366 } else { 365 };
        match days.checked_sub(long) {
            Some(rest) => days = rest,
            None => break,
        }
        year = year.checked_add(1).filter(|year| *year < 10_000)?;
    }
    let february = if is_leap(year) { 29 } else { 28 };
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for (month, long) in (1..).zip(months) {
        match days.checked_sub(long) {
            Some(rest) => days = rest,
            None => return Some((year, month, days.checked_add(1)?)),
        }
    }
    None
}

fn is_leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_like_unix() -> Result<()> {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_709_251_199, "2024-02-29T23:59:59Z"),
            (1_735_689_599, "2024-12-31T23:59:59Z"),
            (1_798_206_382, "2026-12-25T13:46:22Z"),
        ] {
            assert_eq!(of_unix(seconds)?.to_string(), text);
        }
        assert!(of_unix(u64::MAX).is_err());
        assert!(Moment::try_from("2026-12-25".to_owned()).is_err());
        Ok(())
    }
}
