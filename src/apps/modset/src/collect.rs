//! Every file a set of packages puts in the game folder.

use crate::archive;
use crate::digest::{self, Digest};
use crate::download;
use crate::folder;
use crate::package_id::PackageId;
use crate::recipe::Package;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The package's own file: kept exactly as shipped.
    Shipped,
    /// Starting settings: the player's once written.
    Default,
}

#[derive(Clone, Debug)]
pub struct Wanted {
    pub package: PackageId,
    pub kind: Kind,
    pub executable: bool,
    pub sha256: Digest,
    pub bytes: Vec<u8>,
}

pub type WantedFiles = BTreeMap<RelPath, Wanted>;

pub fn files(packages: &Packages) -> Result<WantedFiles> {
    let mut all = WantedFiles::new();
    for package in packages.values() {
        let files = package_files(package).with_context(|| format!("package {}", package.id))?;
        for (path, wanted) in files {
            if let Some(other) = all.get(&path) {
                bail!(
                    "{} and {} both install {path}",
                    other.package,
                    wanted.package
                );
            }
            all.insert(path, wanted);
        }
    }
    Ok(all)
}

fn shipped(package: &Package) -> Result<Vec<(RelPath, Vec<u8>)>> {
    let recipe = &package.recipe;
    match (&package.local, &recipe.archive) {
        (Some(folder), _) => folder::pick(folder, &recipe.files),
        (None, Some(a)) => archive::pick(&download::archive(&a.url, &a.sha256)?, &recipe.files),
        (None, None) if recipe.files.is_empty() => Ok(Vec::new()),
        (None, None) => bail!("it lists files but no archive to get them from"),
    }
}

fn package_files(package: &Package) -> Result<Vec<(RelPath, Wanted)>> {
    let recipe = &package.recipe;
    let shipped = shipped(package)?;
    let defaults = recipe
        .defaults
        .iter()
        .map(|(path, text)| (path.clone(), text.clone().into_bytes()));
    let wanted = |kind, path: RelPath, bytes: Vec<u8>| {
        let executable = recipe.executable.contains(&path);
        let sha256 = digest::of(&bytes);
        (
            path,
            Wanted {
                package: package.id.clone(),
                kind,
                executable,
                sha256,
                bytes,
            },
        )
    };
    Ok(shipped
        .into_iter()
        .map(|(path, bytes)| wanted(Kind::Shipped, path, bytes))
        .chain(defaults.map(|(path, bytes)| wanted(Kind::Default, path, bytes)))
        .collect())
}
