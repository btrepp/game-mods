//! Works out everything a set brings in, and exactly which download of each.

use crate::choice::Choices;
use crate::config;
use crate::fetch;
use crate::game;
use crate::held_at;
use crate::lock::{self, Lock, Locked};
use crate::manifest::Origin;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use crate::set_name::SetName;
use crate::version::Version;
use anyhow::Result;
use std::cell::RefCell;
use std::path::Path;

pub struct Picked {
    pub overrides: Choices,
    pub packages: Packages,
    pub lock: Lock,
}

/// `keep` has the downloads to stay with; anything else gets the newest.
pub fn set(config: &Path, name: &SetName, keep: &[Locked]) -> Result<Picked> {
    let overrides = config::set(config, name)?.manifest.overrides;
    // The newest ones that were looked up, as finding the versions can take a few rounds.
    let looked_up = RefCell::new(Vec::new());
    let package = |id: &PackageId, at: Option<&Version>| {
        let place = overrides.get(id).and_then(|choice| choice.place.as_ref());
        let keep = match (at, lock::get(keep, id)) {
            (None, None) => &looked_up.borrow().clone(),
            _ => keep,
        };
        let fetched = fetch::package(id, at, place, keep, config)?;
        if let (None, Origin::Download { locked, .. }) = (at, &fetched.package.origin) {
            looked_up.borrow_mut().push((**locked).clone());
        }
        Ok(fetched)
    };
    let off = |id: &PackageId| overrides.get(id).is_some_and(|choice| choice.off);
    let packages = held_at::resolve(&PackageId::Set(name.clone()), off, package)?;
    let place = game::which(&overrides, &packages);
    let lock = lock::of(place, &packages);
    Ok(Picked {
        overrides,
        packages,
        lock,
    })
}
