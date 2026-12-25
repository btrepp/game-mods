//! `modset undo`: a set's packages as they were before its last update.

use crate::config;
use crate::lock::{self, Lock, Locked};
use crate::old_locks::{self, Old};
use crate::pick;
use crate::report;
use crate::set_name::SetName;
use crate::undone;
use anyhow::{Context, Result, bail};
use std::path::Path;

pub fn run(config: &Path, set: &SetName, now: &Lock) -> Result<()> {
    let mut passed: Vec<Old> = Vec::new();
    for old in old_locks::all(config, set)? {
        let was = lock::load(&old.file)?;
        passed.push(old);
        let keep = back_to(&was.packages, &now.packages);
        let picked = pick::set(config, set, &keep)?;
        let is_new = |package: &Locked| !now.packages.contains(package);
        if !picked.lock.packages.iter().any(is_new) {
            continue; // it was about mods that aren't in the set now
        }
        lock::save(&config::lock_file(config, set), &picked.lock)?;
        for old in &passed {
            std::fs::remove_file(&old.file).with_context(|| old.file.display().to_string())?;
        }
        undone::add(config, set, &now.packages, &picked.lock.packages)?;
        report::updated(set, &now.packages, &picked.lock.packages);
        return Ok(());
    }
    bail!("there's no update to undo")
}

/// Packages that are new since, or come from somewhere else now, stay as they are.
fn back_to(was: &[Locked], now: &[Locked]) -> Vec<Locked> {
    let still = |old: &&Locked| lock::get(now, &old.name).is_none_or(|new| new.from == old.from);
    let old: Vec<Locked> = was.iter().filter(still).cloned().collect();
    let new = now
        .iter()
        .filter(|new| lock::get(&old, &new.name).is_none())
        .cloned();
    old.iter().cloned().chain(new).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_update_changed() -> Result<()> {
        let locks = |packages: &[(&str, &str, &str)]| -> Result<Vec<Locked>> {
            let one = |(name, from, release): &(&str, &str, &str)| {
                let sha256 = "0".repeat(64);
                let text = format!(
                    "name = 'github:a/{name}'\n{from}\nrelease = '{release}'\nurl = 'https://a.b/c'\nsha256 = '{sha256}'"
                );
                anyhow::Ok(toml::from_str(&text)?)
            };
            packages.iter().map(one).collect()
        };
        let fork = "from = 'github:b/fork'";
        let was = locks(&[("a", "", "1"), ("gone", "", "1"), ("forked", "", "1")])?;
        let now = locks(&[("a", "", "2"), ("added", "", "2"), ("forked", fork, "2")])?;
        let then = locks(&[
            ("a", "", "1"),
            ("gone", "", "1"),
            ("added", "", "2"),
            ("forked", fork, "2"),
        ])?;
        assert_eq!(back_to(&was, &now), then);
        Ok(())
    }
}
