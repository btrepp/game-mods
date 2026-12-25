//! Works out everything a set brings in, and exactly which download of each.

use crate::choice::Choices;
use crate::config;
use crate::fetch;
use crate::game;
use crate::lock::{self, Lock, Locked};
use crate::package_id::PackageId;
use crate::resolve::{self, Packages};
use crate::set_name::SetName;
use anyhow::Result;
use std::path::Path;

pub struct Picked {
    pub overrides: Choices,
    pub packages: Packages,
    pub lock: Lock,
}

/// `keep` has the downloads to stay with; anything else gets the newest.
pub fn set(config: &Path, name: &SetName, before: &Lock, keep: &[Locked]) -> Result<Picked> {
    let overrides = config::set(config, name)?.manifest.overrides;
    let package = |id: &PackageId| {
        let choice = overrides.get(id);
        fetch::package(
            id,
            choice.and_then(|choice| choice.place.as_ref()),
            keep,
            config,
        )
    };
    let off = |id: &PackageId| overrides.get(id).is_some_and(|choice| choice.off);
    let packages = resolve::packages(&PackageId::Set(name.clone()), off, package)?;
    let place = game::which(&overrides, before, &packages);
    let lock = lock::of(place, &packages);
    Ok(Picked {
        overrides,
        packages,
        lock,
    })
}
