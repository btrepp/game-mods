//! Every file a set of packages puts in the game folder.

use crate::archive;
use crate::digest::{self, Digest};
use crate::download;
use crate::folder;
use crate::manifest::{Origin, Package};
use crate::package_id::PackageId;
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
    for (id, package) in packages {
        let files = package_files(id, package).with_context(|| format!("package {id}"))?;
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
    let files = &package.manifest.files;
    match (&package.origin, &package.manifest.source) {
        (Origin::Local(folder), _) => folder::pick(folder, files),
        (Origin::Index(_), Some(source)) => archive::pick(
            &download::archive(&source.url, &source.sha256)?,
            source.root.as_ref(),
            files,
        ),
        (Origin::Index(_), None) if files.is_empty() => Ok(Vec::new()),
        (Origin::Index(_), None) => bail!("it lists files but no [source] to get them from"),
    }
}

fn package_files(id: &PackageId, package: &Package) -> Result<Vec<(RelPath, Wanted)>> {
    let manifest = &package.manifest;
    let shipped = shipped(package)?;
    let defaults = manifest
        .defaults
        .iter()
        .map(|(path, text)| (path.clone(), text.clone().into_bytes()));
    let wanted = |kind, path: RelPath, bytes: Vec<u8>| {
        let executable = manifest.install.executable.contains(&path);
        let sha256 = digest::of(&bytes);
        (
            path,
            Wanted {
                package: id.clone(),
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
