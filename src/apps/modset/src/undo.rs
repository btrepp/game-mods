//! `modset undo`: a set's packages as they were before its last update.

use crate::config;
use crate::lock::{self, Lock, Locked};
use crate::narrow;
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
        let keep = narrow::back_to(&was.packages, &now.packages);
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
