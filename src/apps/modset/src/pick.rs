//! Works out everything a set brings in, and exactly which download of each.

use crate::choice::Choices;
use crate::config;
use crate::fetch;
use crate::game;
use crate::lock::{self, Lock, Locked};
use crate::manifest::Origin;
use crate::newer;
use crate::package_id::PackageId;
use crate::resolve::Packages;
use crate::set_name::SetName;
use crate::version::Want;
use crate::versions;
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
    let looked_up = RefCell::new(keep.to_vec());
    let package = |id: &PackageId, want: &Want| {
        let place = overrides.get(id).and_then(|choice| choice.place.as_ref());
        let known = looked_up.borrow().clone();
        let fetched = fetch::package(id, want, place, &known, config)?;
        if let (Want::Newest, Origin::Git { locked, .. }) = (want, &fetched.package.origin) {
            looked_up.borrow_mut().push((**locked).clone());
        }
        Ok(fetched)
    };
    let packages = versions::resolve(
        &PackageId::Set(name.clone()),
        &overrides,
        package,
        newer::has,
    )?;
    let place = game::which(&overrides, &packages);
    let lock = lock::of(place, &packages);
    Ok(Picked {
        overrides,
        packages,
        lock,
    })
}
