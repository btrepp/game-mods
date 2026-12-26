//! The `modset.lock` that a mod has next to its `modset.toml`: the versions it was made with.

use crate::lock::{Lock, Locked};
use anyhow::{Result, bail};

pub const NAME: &str = "modset.lock";

pub fn read(bytes: &[u8]) -> Result<Vec<Locked>> {
    let lock: Lock = toml::from_str(std::str::from_utf8(bytes)?)?;
    for Locked { name, from, .. } in &lock.packages {
        // Someone else wrote it, so it can't have another repo's mod under that name.
        if let Some(from) = from {
            bail!(
                "{name} is from {from}, by an override, and those only work in the player's own set"
            );
        }
    }
    Ok(lock.packages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_no_overrides() {
        let is_good = |more: &str| {
            let commit = "a".repeat(40);
            let text =
                format!("[[package]]\nname = 'git+https://a.b/c#d'\ncommit = '{commit}'\n{more}");
            read(text.as_bytes()).is_ok()
        };
        assert!(is_good(""));
        assert!(!is_good("from = 'git+https://a.b/other'"));
    }
}
