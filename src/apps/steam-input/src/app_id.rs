//! A Steam app id (e.g. 3357650 for PRAGMATA).

use anyhow::{Result, bail};
use std::fmt;
use std::str::FromStr;

/// Invariant: non-zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppId(u32);

impl AppId {
    pub fn new(id: u32) -> Result<Self> {
        if id == 0 {
            bail!("app id 0");
        }
        Ok(Self(id))
    }
}

impl FromStr for AppId {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        AppId::new(s.parse()?)
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() -> Result<()> {
        assert_eq!("3357650".parse::<AppId>()?.to_string(), "3357650");
        assert!("0".parse::<AppId>().is_err());
        assert!("x".parse::<AppId>().is_err());
        Ok(())
    }
}
