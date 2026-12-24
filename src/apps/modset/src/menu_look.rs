//! What the menu looks like, at any size: a window on a desktop, or a whole TV.

use crate::canvas::{self, Area, Canvas};
use crate::menu::Menu;
use fontdue::Font;

const BACK: u32 = 0x17_1d_25;
const ITEM: u32 = 0x23_2b_36;
const PICKED: u32 = 0x1a_9f_ff;
const TEXT: u32 = 0xff_ff_ff;
const DIM: u32 = 0x9a_a6_b5;

const HINT: &str = "A or Enter starts it, B or Esc goes back";

pub fn draw(menu: &Menu, left: Option<u64>, font: &Font, width: u16, height: u16) -> Canvas {
    let mut canvas = canvas::new(width.into(), height.into(), BACK);
    let line = line(menu.items.len(), height);
    let across = |y: f32, height: f32| Area {
        x: 0.0,
        y,
        width: width.into(),
        height,
    };
    canvas::text(
        &mut canvas,
        font,
        &menu.title,
        line * 0.5,
        &across(line * 0.5, line),
        TEXT,
    );
    for (item, text) in menu.items.iter().enumerate() {
        let area = area(item, menu.items.len(), width, height);
        let picked = item == menu.at;
        canvas::fill(&mut canvas, &area, if picked { PICKED } else { ITEM });
        canvas::text(&mut canvas, font, text, line * 0.45, &area, TEXT);
    }
    let hint = match left {
        Some(left) => format!("Starts in {left}"),
        None => HINT.to_owned(),
    };
    let bottom = across(f32::from(height) - line * 1.25, line);
    canvas::text(&mut canvas, font, &hint, line * 0.32, &bottom, DIM);
    canvas
}

/// Something to read, as big as fits.
pub fn message(text: &str, font: &Font, width: u16, height: u16) -> Canvas {
    let mut canvas = canvas::new(width.into(), height.into(), BACK);
    let (line, wide) = (line(3, height), f32::from(width) * 0.9);
    let room = f32::from(height) - line * 2.0;
    let sizes = [0.4, 0.32, 0.25, 0.2, 0.15].map(|part| line * part);
    let broken = sizes.map(|size| (size, canvas::lines(font, text, size, wide)));
    let fits = |(size, lines): &&(f32, Vec<String>)| lines.len() as f32 * size * 1.5 <= room;
    if let Some((size, lines)) = broken.iter().find(fits).or(broken.last()) {
        let tall = size * 1.5;
        let top = line * 0.5 + (room - lines.len() as f32 * tall) / 2.0;
        for (row, text) in lines.iter().enumerate() {
            let y = top + row as f32 * tall;
            let area = Area {
                x: f32::from(width) * 0.05,
                y,
                width: wide,
                height: tall,
            };
            canvas::text(&mut canvas, font, text, *size, &area, TEXT);
        }
    }
    let y = f32::from(height) - line * 1.25;
    let bottom = Area {
        x: 0.0,
        y,
        width: width.into(),
        height: line,
    };
    canvas::text(
        &mut canvas,
        font,
        "A or Enter closes this",
        line * 0.32,
        &bottom,
        DIM,
    );
    canvas
}

/// Shown while there's something to wait for.
pub fn wait(text: &str, font: &Font, width: u16, height: u16) -> Canvas {
    let mut canvas = canvas::new(width.into(), height.into(), BACK);
    let all = Area {
        x: 0.0,
        y: 0.0,
        width: width.into(),
        height: height.into(),
    };
    canvas::text(&mut canvas, font, text, line(3, height) * 0.45, &all, TEXT);
    canvas
}

/// Which item is there.
pub fn item_at(menu: &Menu, x: i16, y: i16, width: u16, height: u16) -> Option<usize> {
    let count = menu.items.len();
    (0..count).find(|item| canvas::contains(&area(*item, count, width, height), x.into(), y.into()))
}

fn line(items: usize, height: u16) -> f32 {
    f32::from(height) / (items.max(3) as f32 * 1.2 + 3.5)
}

fn area(item: usize, items: usize, width: u16, height: u16) -> Area {
    let (line, width) = (line(items, height), f32::from(width));
    let wide = (line * 9.0).min(width * 0.9);
    Area {
        x: (width - wide) / 2.0,
        y: line * (1.9 + item as f32 * 1.2),
        width: wide,
        height: line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu;
    use std::time::Instant;

    #[test]
    fn finds_items_where_they_are_drawn() -> anyhow::Result<()> {
        let items = ["a", "b", "none"].map(str::to_owned).into();
        let menu = menu::new("Game".to_owned(), items, 0, Instant::now());
        for (width, height) in [(640, 400), (3840, 2160)] {
            let canvas = draw(&menu, None, &canvas::font()?, width, height);
            let middle = i16::try_from(width / 2)?;
            let found: Vec<usize> = (0..i16::try_from(height)?)
                .filter_map(|y| item_at(&menu, middle, y, width, height))
                .collect();
            assert!(found.is_sorted() && [0, 1, 2].iter().all(|item| found.contains(item)));
            assert!(canvas.pixels.contains(&PICKED));
            assert_eq!(item_at(&menu, 0, 0, width, height), None);
        }
        Ok(())
    }
}
