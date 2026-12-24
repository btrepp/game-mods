//! Choosing one of a few things. The first press stops the countdown, so nobody is rushed, and with no
//! press at all, the game still starts: Steam can have the pad set up in a way that leaves nothing to read.

use std::time::{Duration, Instant};

pub struct Menu {
    pub title: String,
    pub items: Vec<String>,
    pub at: usize,
    /// When it goes ahead by itself.
    pub until: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Up,
    Down,
    Go,
    Leave,
    /// The mouse on an item.
    Over(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Chosen(usize),
    Left,
}

const PATIENCE: Duration = Duration::from_secs(10);

pub fn new(title: String, items: Vec<String>, at: usize, now: Instant) -> Menu {
    Menu {
        title,
        items,
        at,
        until: now.checked_add(PATIENCE),
    }
}

pub fn press(menu: &mut Menu, press: Press) -> Option<Outcome> {
    menu.until = None;
    let last = menu.items.len().saturating_sub(1);
    match press {
        Press::Up => menu.at = menu.at.checked_sub(1).unwrap_or(last),
        Press::Down => menu.at = menu.at.checked_add(1).filter(|at| *at <= last).unwrap_or(0),
        Press::Over(item) => menu.at = item.min(last),
        Press::Go => return Some(Outcome::Chosen(menu.at)),
        Press::Leave => return Some(Outcome::Left),
    }
    None
}

/// Seconds left, rounded up.
pub fn left(menu: &Menu, now: Instant) -> Option<u64> {
    let left = menu.until?.saturating_duration_since(now);
    Some(left.as_millis().div_ceil(1000).try_into().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_round_and_stops_counting() {
        let now = Instant::now();
        let items = ["a", "b", "none"].map(str::to_owned).into();
        let mut menu = new("Game".to_owned(), items, 1, now);
        assert_eq!(left(&menu, now), Some(10));
        assert_eq!(press(&mut menu, Press::Down), None);
        assert_eq!((menu.at, left(&menu, now)), (2, None));
        press(&mut menu, Press::Down);
        assert_eq!(menu.at, 0);
        press(&mut menu, Press::Up);
        assert_eq!(press(&mut menu, Press::Go), Some(Outcome::Chosen(2)));
        assert_eq!(press(&mut menu, Press::Leave), Some(Outcome::Left));
    }
}
