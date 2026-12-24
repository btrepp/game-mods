//! Asks which of a game's sets to start it with, in a window for a mouse, a keyboard or a pad.

use crate::app_id::AppId;
use crate::canvas;
use crate::menu::{self, Menu, Outcome, Press};
use crate::menu_look;
use crate::pads::{self, Pads};
use crate::window::{self, Happened, Window};
use anyhow::Result;
use fontdue::Font;
use std::time::{Duration, Instant};

pub struct Popup {
    window: Window,
    font: Font,
}

pub fn open(title: &str, app: AppId) -> Result<Popup> {
    Ok(Popup {
        window: window::open(title, app)?,
        font: canvas::font()?,
    })
}

/// `None` if the player would rather not start it.
pub fn choose(
    popup: &mut Popup,
    title: &str,
    items: Vec<String>,
    at: usize,
) -> Result<Option<usize>> {
    let mut menu = menu::new(title.to_owned(), items, at, Instant::now());
    let mut pads = Pads::default();
    let mut drawn = None;
    let mut parked = None;
    loop {
        let mut presses = pads::presses(&mut pads);
        for happened in window::events(&mut popup.window)? {
            if happened == Happened::Shown {
                (drawn, parked) = (None, None);
            }
            if stays_parked(&mut parked, happened) {
                continue;
            }
            presses.extend(understood(happened, &menu, &popup.window));
        }
        for press in presses {
            match menu::press(&mut menu, press) {
                Some(Outcome::Chosen(item)) => return Ok(Some(item)),
                Some(Outcome::Left) => return Ok(None),
                None => {}
            }
        }
        let left = menu::left(&menu, Instant::now());
        if left == Some(0) {
            return Ok(Some(menu.at));
        }
        let now = Some((menu.at, left));
        if drawn != now {
            let (width, height) = (popup.window.width, popup.window.height);
            window::show(
                &popup.window,
                &menu_look::draw(&menu, left, &popup.font, width, height),
            )?;
            drawn = now;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Until the player has read it.
pub fn tell(popup: &mut Popup, text: &str) -> Result<()> {
    let mut pads = Pads::default();
    loop {
        let mut done = !pads::presses(&mut pads).is_empty();
        for happened in window::events(&mut popup.window)? {
            match happened {
                Happened::Shown => {
                    let (width, height) = (popup.window.width, popup.window.height);
                    let look = menu_look::message(text, &popup.font, width, height);
                    window::show(&popup.window, &look)?;
                }
                Happened::Key(_) | Happened::Click(..) | Happened::Closed => done = true,
                Happened::Pointer(..) => {}
            }
        }
        if done {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Stays until the popup is dropped.
pub fn wait(popup: &Popup, text: &str) -> Result<()> {
    let window = &popup.window;
    window::show(
        window,
        &menu_look::wait(text, &popup.font, window.width, window.height),
    )
}

/// Game Mode puts the pointer in the middle of a new window, which isn't the player pointing at anything.
fn stays_parked(parked: &mut Option<(i16, i16)>, happened: Happened) -> bool {
    const NEAR: u16 = 8;
    let Happened::Pointer(x, y) = happened else {
        return false;
    };
    let (was_x, was_y) = *parked.get_or_insert((x, y));
    x.abs_diff(was_x) < NEAR && y.abs_diff(was_y) < NEAR
}

fn understood(happened: Happened, menu: &Menu, window: &Window) -> Vec<Press> {
    let item = |x, y| menu_look::item_at(menu, x, y, window.width, window.height);
    match happened {
        Happened::Shown => Vec::new(),
        Happened::Closed => vec![Press::Leave],
        Happened::Key(code) => key(code).into_iter().collect(),
        // Not each time it moves a little.
        Happened::Pointer(x, y) => {
            let other = item(x, y).filter(|item| *item != menu.at);
            other.map(Press::Over).into_iter().collect()
        }
        Happened::Click(x, y) => {
            item(x, y).map_or_else(Vec::new, |item| vec![Press::Over(item), Press::Go])
        }
    }
}

/// These are in the same place on every keyboard.
fn key(code: u8) -> Option<Press> {
    match code {
        111 => Some(Press::Up),
        116 => Some(Press::Down),
        36 | 65 | 104 => Some(Press::Go), // Enter, space, and the number pad's Enter
        9 => Some(Press::Leave),          // Esc
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pointer_counts_once_it_moves() {
        let mut parked = None;
        assert!(stays_parked(&mut parked, Happened::Pointer(432, 288)));
        assert!(stays_parked(&mut parked, Happened::Pointer(433, 288)));
        assert!(!stays_parked(&mut parked, Happened::Pointer(432, 320)));
        assert!(!stays_parked(&mut parked, Happened::Click(432, 288)));
    }
}
