//! Drawing text and boxes into pixels.

use anyhow::{Result, anyhow};
use fontdue::{Font, FontSettings};

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    /// Row by row, as `0xRRGGBB`.
    pub pixels: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn new(width: usize, height: usize, colour: u32) -> Canvas {
    Canvas {
        width,
        height,
        pixels: vec![colour; width.saturating_mul(height)],
    }
}

pub fn font() -> Result<Font> {
    Font::from_bytes(dejavu::sans::regular(), FontSettings::default()).map_err(|e| anyhow!(e))
}

pub fn contains(area: &Area, x: f32, y: f32) -> bool {
    x >= area.x && y >= area.y && x < area.x + area.width && y < area.y + area.height
}

pub fn fill(canvas: &mut Canvas, area: &Area, colour: u32) {
    let (left, right) = (area.x.max(0.0) as usize, (area.x + area.width) as usize);
    let (top, bottom) = (area.y.max(0.0) as usize, (area.y + area.height) as usize);
    let rows = canvas.pixels.chunks_exact_mut(canvas.width.max(1));
    for row in rows.take(bottom).skip(top) {
        for pixel in row.iter_mut().take(right).skip(left) {
            *pixel = colour;
        }
    }
}

pub fn width(font: &Font, text: &str, size: f32) -> f32 {
    text.chars()
        .map(|c| font.metrics(c, size).advance_width)
        .sum()
}

/// Broken between words, to fit a width.
pub fn lines(font: &Font, text: &str, size: f32, wide: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        match (
            longer.filter(|line| width(font, line, size) <= wide),
            lines.last_mut(),
        ) {
            (Some(longer), Some(last)) => *last = longer,
            (None, _) | (_, None) => lines.push(word.to_owned()),
        }
    }
    lines
}

/// In the middle of the area. Text that's too wide is made smaller.
pub fn text(canvas: &mut Canvas, font: &Font, text: &str, size: f32, area: &Area, colour: u32) {
    let size = size * (area.width / width(font, text, size).max(1.0)).min(1.0);
    let mut x = area.x + (area.width - width(font, text, size)) / 2.0;
    let baseline = area.y + area.height / 2.0 + size * 0.36; // half a capital
    for c in text.chars() {
        let (shape, cover) = font.rasterize(c, size);
        let top = baseline - shape.height as f32 - shape.ymin as f32;
        let left = x + shape.xmin as f32;
        for (row, line) in cover.chunks_exact(shape.width.max(1)).enumerate() {
            for (column, amount) in line.iter().enumerate() {
                let (x, y) = (left + column as f32, top + row as f32);
                blend(canvas, x, y, colour, *amount);
            }
        }
        x += shape.advance_width;
    }
}

fn blend(canvas: &mut Canvas, x: f32, y: f32, colour: u32, amount: u8) {
    if x < 0.0 || y < 0.0 || x as usize >= canvas.width {
        return;
    }
    let at = (y as usize)
        .saturating_mul(canvas.width)
        .saturating_add(x as usize);
    if let Some(pixel) = canvas.pixels.get_mut(at) {
        *pixel = mixed(*pixel, colour, f32::from(amount) / 255.0);
    }
}

fn mixed(under: u32, over: u32, amount: f32) -> u32 {
    let [_, r, g, b] = under.to_be_bytes();
    let [_, red, green, blue] = over.to_be_bytes();
    let mix = |a: u8, b: u8| (f32::from(a) * (1.0 - amount) + f32::from(b) * amount).round() as u8;
    u32::from_be_bytes([0, mix(r, red), mix(g, green), mix(b, blue)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_lines_between_words() -> Result<()> {
        let font = font()?;
        let wide = width(&font, "one two", 20.0) + 1.0;
        assert_eq!(
            lines(&font, "one two three", 20.0, wide),
            ["one two", "three"]
        );
        assert_eq!(lines(&font, "one two", 20.0, 1.0), ["one", "two"]);
        Ok(())
    }

    #[test]
    fn stays_inside() -> Result<()> {
        let mut canvas = new(40, 20, 0);
        let all = Area {
            x: -5.0,
            y: -5.0,
            width: 90.0,
            height: 30.0,
        };
        text(&mut canvas, &font()?, "Wide text", 60.0, &all, 0xff_ff_ff);
        assert!(canvas.pixels.iter().any(|pixel| *pixel != 0));
        fill(&mut canvas, &all, 0x12_34_56);
        assert!(canvas.pixels.iter().all(|pixel| *pixel == 0x12_34_56));
        assert_eq!(mixed(0, 0xff_80_00, 1.0), 0xff_80_00);
        Ok(())
    }
}
