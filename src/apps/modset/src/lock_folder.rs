//! `modset lock`: writes the `modset.lock` of a mod that somebody is making. It's as if a set had that mod, so the
//! newest of what it lists, and what those were made with. Or if it's only about one, the others stay.

use crate::choice::Choices;
use crate::fetch;
use crate::folder;
use crate::home;
use crate::lock::{self, Locked};
use crate::newer;
use crate::package_id::PackageId;
use crate::report;
use crate::set_name::SetName;
use crate::shipped_lock;
use crate::version::Want;
use crate::versions;
use anyhow::{Context, Result, bail};
use std::path::Path;

const HEADER: &str =
    "# Written by modset. Run `modset lock` on this folder to pick the newest versions.\n\n";

pub fn run(config: &Path, dir: &Path, only: Option<&PackageId>) -> Result<()> {
    let file = dir.join(shipped_lock::NAME);
    let before = lock::load(&file)?;
    let keep = match only {
        Some(only) => but(&before.packages, only),
        None => Vec::new(),
    };
    let root = PackageId::Set(SetName::try_from("this-mod".to_owned())?);
    let package = |id: &PackageId, want: &Want| {
        if *id == root {
            folder::package(dir)
        } else if matches!(id, PackageId::Set(_)) {
            bail!("others don't have your sets, so a mod can't require one")
        } else {
            fetch::package(id, want, None, &keep, config)
        }
    };
    let packages = versions::resolve(&root, &Choices::new(), package, newer::has)?;
    home::find(&packages)?;
    if let Some(only) = only
        && !packages.contains_key(only)
    {
        bail!("nothing in it needs {only}");
    }
    let mut after = lock::of(None, &packages);
    after.packages = newer::unless_same(&after.packages, &before.packages);
    if after.packages.is_empty() {
        say!("it needs nothing else, so it has no {}", shipped_lock::NAME);
        return match file.exists() {
            true => std::fs::remove_file(&file).with_context(|| file.display().to_string()),
            false => Ok(()),
        };
    }
    if after == before {
        say!("{}: up to date", file.display());
        return Ok(());
    }
    lock::write(&file, HEADER, &after)?;
    say!(
        "wrote {}. Try the mod with these before you publish it:",
        file.display()
    );
    report::versions(&before.packages, &after.packages);
    Ok(())
}

fn but(locked: &[Locked], only: &PackageId) -> Vec<Locked> {
    let others = locked.iter().filter(|locked| locked.name != *only);
    others.cloned().collect()
}
