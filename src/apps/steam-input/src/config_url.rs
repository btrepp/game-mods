//! A Steam Input layout URL, as the client names layouts.

use anyhow::{Result, bail};

/// Invariant: one of the schemes the Steam client uses for layouts
/// (`template://`, `workshop://`, `autosave://`, `usercloud://`, `game://`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigUrl(String);

const SCHEMES: [&str; 5] = [
    "template://",
    "workshop://",
    "autosave://",
    "usercloud://",
    "game://",
];

impl ConfigUrl {
    pub fn new(url: &str) -> Result<Self> {
        if !SCHEMES.iter().any(|s| url.starts_with(s)) {
            bail!(
                "unknown layout url {url} (expected one of {})",
                SCHEMES.join(", ")
            );
        }
        Ok(Self(url.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_schemes_only() {
        assert!(ConfigUrl::new("template://controller_neptune_gamepad_joystick.vdf").is_ok());
        assert!(ConfigUrl::new("autosave:///home/deck/x.vdf").is_ok());
        assert!(ConfigUrl::new("game://pragmata_gamepad.vdf").is_ok());
        assert!(ConfigUrl::new("usercloud://3357650/FXA9961800D88").is_ok());
        assert!(ConfigUrl::new("https://example.com").is_err());
    }
}
