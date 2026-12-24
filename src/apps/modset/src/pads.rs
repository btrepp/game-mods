//! Buttons of any game controller, read from Linux itself. That's also how Steam passes on the ones that
//! it has taken over.

use crate::menu::Press;
use evdev::{AbsoluteAxisCode, Device, EventType, InputEvent, KeyCode};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Pads {
    /// Files that were looked at already, pads or not.
    seen: BTreeSet<PathBuf>,
    open: Vec<Pad>,
    looked: Option<Instant>,
    /// The last press, and when.
    last: Option<(Press, Instant)>,
}

struct Pad {
    device: Device,
    /// How far the stick has to go: half of what it can.
    far: i32,
    stick: Tilt,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tilt {
    Up,
    Middle,
    Down,
}

/// Steam's own copy of a pad says the same as the pad.
const SAME: Duration = Duration::from_millis(100);

/// What was pressed since the last time.
pub fn presses(pads: &mut Pads) -> Vec<Press> {
    let now = Instant::now();
    if pads
        .looked
        .is_none_or(|then| now.saturating_duration_since(then) > Duration::from_secs(1))
    {
        pads.looked = Some(now);
        look(pads);
    }
    let mut all = Vec::new();
    // One that can't be read any more was unplugged.
    pads.open.retain_mut(|pad| match read(pad) {
        Ok(pressed) => {
            all.extend(pressed);
            true
        }
        Err(e) => e.kind() == std::io::ErrorKind::WouldBlock,
    });
    let mut last = pads.last;
    all.retain(|press| {
        let again = last.is_some_and(|(before, then)| {
            before == *press && now.saturating_duration_since(then) < SAME
        });
        last = if again { last } else { Some((*press, now)) };
        !again
    });
    pads.last = last;
    all
}

/// Steam can add one while the menu is open.
fn look(pads: &mut Pads) {
    let files = std::fs::read_dir("/dev/input")
        .into_iter()
        .flatten()
        .flatten();
    for file in files.map(|entry| entry.path()) {
        let is_events = file
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("event"));
        if !is_events || pads.seen.contains(&file) {
            continue;
        }
        // It can take a moment until a new one may be read.
        let Ok(device) = Device::open(&file) else {
            continue;
        };
        pads.seen.insert(file);
        let is_pad = device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::BTN_SOUTH));
        if is_pad && device.set_nonblocking(true).is_ok() {
            let far = far(&device);
            let stick = Tilt::Middle;
            pads.open.push(Pad { device, far, stick });
        }
    }
}

fn far(device: &Device) -> i32 {
    let axes = device.get_absinfo().into_iter().flatten();
    // Ones with 0 at an end, instead of in the middle, aren't for this.
    axes.filter(|(axis, range)| *axis == AbsoluteAxisCode::ABS_Y && range.minimum() < 0)
        .map(|(_, range)| range.maximum() / 2)
        .next()
        .unwrap_or(i32::MAX)
}

fn read(pad: &mut Pad) -> std::io::Result<Vec<Press>> {
    let events: Vec<InputEvent> = pad.device.fetch_events()?.collect();
    let mut stick = pad.stick;
    let pressed = events
        .iter()
        .filter_map(|event| press(event, pad.far, &mut stick))
        .collect();
    pad.stick = stick;
    Ok(pressed)
}

fn press(event: &InputEvent, far: i32, stick: &mut Tilt) -> Option<Press> {
    let (kind, code, value) = (event.event_type(), event.code(), event.value());
    if kind == EventType::KEY && value == 1 {
        return button(KeyCode::new(code));
    }
    if kind != EventType::ABSOLUTE {
        return None;
    }
    match AbsoluteAxisCode(code) {
        AbsoluteAxisCode::ABS_HAT0Y if value < 0 => Some(Press::Up),
        AbsoluteAxisCode::ABS_HAT0Y if value > 0 => Some(Press::Down),
        AbsoluteAxisCode::ABS_Y => {
            let before = *stick;
            *stick = tilt(value, far);
            (*stick != before).then_some(*stick).and_then(pushed)
        }
        _ => None,
    }
}

fn button(code: KeyCode) -> Option<Press> {
    match code {
        KeyCode::BTN_SOUTH | KeyCode::BTN_START => Some(Press::Go),
        KeyCode::BTN_EAST => Some(Press::Leave),
        KeyCode::BTN_DPAD_UP => Some(Press::Up),
        KeyCode::BTN_DPAD_DOWN => Some(Press::Down),
        _ => None,
    }
}

fn tilt(value: i32, far: i32) -> Tilt {
    if value > far {
        Tilt::Down
    } else if value < far.saturating_neg() {
        Tilt::Up
    } else {
        Tilt::Middle
    }
}

fn pushed(tilt: Tilt) -> Option<Press> {
    match tilt {
        Tilt::Up => Some(Press::Up),
        Tilt::Down => Some(Press::Down),
        Tilt::Middle => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_stick_is_one_press() {
        let mut stick = Tilt::Middle;
        let y = AbsoluteAxisCode::ABS_Y.0;
        let mut at = |value| {
            let event = InputEvent::new(EventType::ABSOLUTE.0, y, value);
            press(&event, 16000, &mut stick)
        };
        assert_eq!(at(9000), None);
        assert_eq!(at(20000), Some(Press::Down));
        assert_eq!(at(32000), None);
        assert_eq!(at(0), None);
        assert_eq!(at(-32000), Some(Press::Up));
    }

    #[test]
    fn letting_go_of_a_button_does_nothing() {
        let a = |value| InputEvent::new(EventType::KEY.0, KeyCode::BTN_SOUTH.0, value);
        assert_eq!(press(&a(1), 1, &mut Tilt::Middle), Some(Press::Go));
        assert_eq!(press(&a(0), 1, &mut Tilt::Middle), None);
    }
}
