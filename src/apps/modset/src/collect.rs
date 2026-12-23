//! Every file a set of packages puts in the game folder.

use crate::archive;
use crate::digest::{self, Digest};
use crate::download;
use crate::folder;
use crate::manifest::{Manifest, Origin, Package};
use crate::package_id::PackageId;
use crate::patch::{self, Patches};
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The package's own file: kept exactly as shipped.
    Shipped,
    /// Only settings: the rest of it is the player's.
    Default,
}

#[derive(Clone, Debug)]
pub struct Wanted {
    pub kind: Kind,
    pub executable: bool,
    pub sha256: Digest,
    pub bytes: Vec<u8>,
}

pub type WantedFiles = BTreeMap<RelPath, Wanted>;

pub fn files(packages: &Packages, patches: &Patches) -> Result<WantedFiles> {
    let mut all = WantedFiles::new();
    let mut from: BTreeMap<RelPath, &PackageId> = BTreeMap::new();
    for (id, package) in packages {
        for (path, wanted) in
            package_files(package, patches).with_context(|| format!("package {id}"))?
        {
            if let Some(other) = from.insert(path.clone(), id) {
                bail!("{other} and {id} both install {path}");
            }
            all.insert(path, wanted);
        }
    }
    Ok(all)
}

fn shipped(package: &Package, patches: &Patches) -> Result<Vec<(RelPath, Vec<u8>)>> {
    let Manifest { files, source, .. } = &package.manifest;
    match (source, &package.origin) {
        (Some(source), _) => archive::pick(
            &download::archive(patch::mirror(patches, &source.url)?, &source.sha256)?,
            &RelPath::folder(),
            files,
        ),
        (None, Origin::Local(folder)) => folder::pick(folder, files),
        (None, Origin::Download { root, zip, .. }) => archive::pick(zip, root, files),
    }
}

fn package_files(package: &Package, patches: &Patches) -> Result<Vec<(RelPath, Wanted)>> {
    let manifest = &package.manifest;
    let wanted = |(path, bytes): (RelPath, Vec<u8>)| {
        let executable = manifest.executable.contains(&path);
        let sha256 = digest::of(&bytes);
        (
            path,
            Wanted {
                kind: Kind::Shipped,
                executable,
                sha256,
                bytes,
            },
        )
    };
    Ok(shipped(package, patches)?.into_iter().map(wanted).collect())
}
