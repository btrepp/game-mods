//! A window, straight from X11, which Steam's Game Mode and all desktops have.

use crate::app_id::AppId;
use crate::canvas::Canvas;
use anyhow::{Context, Result};
use std::borrow::Cow;
use x11rb::COPY_DEPTH_FROM_PARENT;
use x11rb::connection::Connection as _;
use x11rb::image::{BitsPerPixel, Image, ImageOrder, ScanlinePad};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask, PropMode, Screen,
    WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub struct Window {
    connection: RustConnection,
    id: u32,
    pen: u32,
    depth: u8,
    close: u32,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happened {
    /// It needs drawing.
    Shown,
    /// By where it is on the keyboard.
    Key(u8),
    Pointer(i16, i16),
    Click(i16, i16),
    Closed,
}

pub fn open(title: &str, app: AppId) -> Result<Window> {
    let (connection, screen) = x11rb::connect(None)?;
    let screen = connection.setup().roots.get(screen).context("no screen")?;
    let (screen_width, screen_height) = (screen.width_in_pixels, screen.height_in_pixels);
    let height = (screen_height / 5).saturating_mul(2).max(300);
    let width = height.saturating_mul(3).saturating_div(2).min(screen_width);
    let (id, depth) = (connection.generate_id()?, screen.root_depth);
    create(&connection, screen, id, (width, height))?;
    let atom = |name: &str| -> Result<u32> {
        Ok(connection
            .intern_atom(false, name.as_bytes())?
            .reply()?
            .atom)
    };
    let text = atom("UTF8_STRING")?;
    let name = atom("_NET_WM_NAME")?;
    connection.change_property8(PropMode::REPLACE, id, name, text, title.as_bytes())?;
    let class = b"modset\0modset\0";
    let string = AtomEnum::STRING;
    connection.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, string, class)?;
    let (kind, dialog) = (
        atom("_NET_WM_WINDOW_TYPE")?,
        atom("_NET_WM_WINDOW_TYPE_DIALOG")?,
    );
    connection.change_property32(PropMode::REPLACE, id, kind, AtomEnum::ATOM, &[dialog])?;
    let (protocols, close) = (atom("WM_PROTOCOLS")?, atom("WM_DELETE_WINDOW")?);
    connection.change_property32(PropMode::REPLACE, id, protocols, AtomEnum::ATOM, &[close])?;
    // Game Mode only shows windows that it knows are the game's.
    let (game, number) = (atom("STEAM_GAME")?, AtomEnum::CARDINAL);
    connection.change_property32(PropMode::REPLACE, id, game, number, &[app.0])?;
    let pen = connection.generate_id()?;
    connection.create_gc(pen, id, &CreateGCAux::new())?;
    connection.map_window(id)?;
    connection.flush()?;
    Ok(Window {
        connection,
        id,
        pen,
        depth,
        close,
        width,
        height,
    })
}

fn create(
    connection: &RustConnection,
    screen: &Screen,
    id: u32,
    (width, height): (u16, u16),
) -> Result<()> {
    let middle = |all: u16, own: u16| i16::try_from(all.saturating_sub(own) / 2).unwrap_or(0);
    let events = EventMask::EXPOSURE
        | EventMask::STRUCTURE_NOTIFY
        | EventMask::KEY_PRESS
        | EventMask::BUTTON_PRESS
        | EventMask::POINTER_MOTION;
    connection.create_window(
        COPY_DEPTH_FROM_PARENT,
        id,
        screen.root,
        middle(screen.width_in_pixels, width),
        middle(screen.height_in_pixels, height),
        width,
        height,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new().event_mask(events),
    )?;
    Ok(())
}

pub fn events(window: &mut Window) -> Result<Vec<Happened>> {
    let mut all = Vec::new();
    while let Some(event) = window.connection.poll_for_event()? {
        all.extend(understood(window, &event));
    }
    Ok(all)
}

fn understood(window: &mut Window, event: &Event) -> Option<Happened> {
    if let Event::Expose(_) = event {
        return Some(Happened::Shown);
    }
    if let Event::ConfigureNotify(now) = event {
        let before = (window.width, window.height);
        (window.width, window.height) = (now.width, now.height);
        return (before != (now.width, now.height)).then_some(Happened::Shown);
    }
    if let Event::KeyPress(key) = event {
        return Some(Happened::Key(key.detail));
    }
    if let Event::MotionNotify(at) = event {
        return Some(Happened::Pointer(at.event_x, at.event_y));
    }
    if let Event::ButtonPress(at) = event {
        return (at.detail == 1).then_some(Happened::Click(at.event_x, at.event_y));
    }
    if let Event::ClientMessage(said) = event {
        let close = said.data.as_data32().first() == Some(&window.close);
        return close.then_some(Happened::Closed);
    }
    None
}

pub fn show(window: &Window, canvas: &Canvas) -> Result<()> {
    let bytes: Vec<u8> = canvas.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let image = Image::new(
        canvas.width.try_into()?,
        canvas.height.try_into()?,
        ScanlinePad::Pad32,
        window.depth,
        BitsPerPixel::B32,
        ImageOrder::LsbFirst,
        Cow::Owned(bytes),
    )?;
    let image = image.native(window.connection.setup())?;
    image.put(&window.connection, window.id, window.pen, 0, 0)?;
    window.connection.sync()?;
    Ok(())
}
