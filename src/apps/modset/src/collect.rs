//! Every file a set of packages installs.

use crate::archive;
use crate::choice::Choices;
use crate::dest::{self, Dest};
use crate::digest::{self, Digest};
use crate::download;
use crate::folder;
use crate::link::Link;
use crate::manifest::{Manifest, Origin, Package};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::resolve::{self, Packages};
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

pub type WantedFiles = BTreeMap<Dest, Wanted>;

pub fn files(packages: &Packages, choices: &Choices) -> Result<WantedFiles> {
    let exe_dir = resolve::exe_dir(packages)?;
    let mut all = WantedFiles::new();
    let mut from: BTreeMap<Dest, &PackageId> = BTreeMap::new();
    for (id, package) in packages {
        let mirror = choices.get(id).and_then(|choice| choice.source.as_ref());
        for (path, wanted) in
            package_files(package, mirror, exe_dir).with_context(|| format!("package {id}"))?
        {
            if let Some(other) = from.insert(path.clone(), id) {
                bail!("{other} and {id} both install {path}");
            }
            all.insert(path, wanted);
        }
    }
    Ok(all)
}

fn shipped(package: &Package, mirror: Option<&Link>) -> Result<Vec<(RelPath, Vec<u8>)>> {
    let Manifest { files, source, .. } = &package.manifest;
    match (source, &package.origin) {
        (Some(source), _) => archive::pick(
            &download::archive(mirror.unwrap_or(&source.url), &source.sha256)?,
            &RelPath::folder(),
            files,
        ),
        (None, _) if mirror.is_some() => bail!("it has no separate download to give a source for"),
        (None, Origin::Local(folder)) => folder::pick(folder, files),
        (None, Origin::Download { root, zip, .. }) => archive::pick(zip, root, files),
    }
}

fn package_files(
    package: &Package,
    mirror: Option<&Link>,
    exe_dir: Option<&RelPath>,
) -> Result<Vec<(Dest, Wanted)>> {
    let manifest = &package.manifest;
    let wanted = |(path, bytes): (RelPath, Vec<u8>)| {
        let executable = manifest.executable.contains(&path);
        let sha256 = digest::of(&bytes);
        let dest = dest::resolve(&path, exe_dir)?;
        Ok((
            dest,
            Wanted {
                kind: Kind::Shipped,
                executable,
                sha256,
                bytes,
            },
        ))
    };
    shipped(package, mirror)?.into_iter().map(wanted).collect()
}
