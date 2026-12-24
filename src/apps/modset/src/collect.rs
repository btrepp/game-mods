//! Every file a set of packages installs.

use crate::archive::{self, Picked};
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
        let choice = choices.get(id);
        if choice.is_some_and(|choice| choice.external) {
            continue;
        }
        if let Some(by_hand) = &package.manifest.by_hand {
            bail!("modset can't install {id} yet: {by_hand}");
        }
        let mirror = choice.and_then(|choice| choice.source.as_ref());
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

/// Files that a package the player installed themselves would have, but aren't there.
pub fn missing(
    package: &Package,
    exe_dir: Option<&RelPath>,
    exists: impl Fn(&Dest) -> bool,
) -> Result<Vec<Dest>> {
    let named = package.manifest.files.values();
    let dests = named
        .map(|path| dest::resolve(path, exe_dir))
        .collect::<Result<Vec<_>>>()?;
    Ok(dests.into_iter().filter(|dest| !exists(dest)).collect())
}

fn shipped(package: &Package, mirror: Option<&Link>) -> Result<Vec<Picked>> {
    let Manifest { files, source, .. } = &package.manifest;
    match (source, &package.origin) {
        (Some(source), _) => archive::pick(
            &download::archive(mirror.unwrap_or(&source.url), &source.sha256)?,
            &RelPath::folder(),
            files,
        ),
        (None, _) if mirror.is_some() => bail!("it has no separate download to give a source for"),
        (None, Origin::Local(folder)) => folder::pick(folder, files),
        (
            None,
            Origin::Download {
                archive: Some(own), ..
            },
        ) => archive::pick(&own.bytes, &own.root, files),
        (None, Origin::Download { archive: None, .. }) if files.is_empty() => Ok(Vec::new()),
        (None, Origin::Download { archive: None, .. }) => {
            bail!("it's only a modset.toml, so it needs a [source] to get its files from")
        }
    }
}

fn package_files(
    package: &Package,
    mirror: Option<&Link>,
    exe_dir: Option<&RelPath>,
) -> Result<Vec<(Dest, Wanted)>> {
    let wanted = |Picked {
                      path,
                      bytes,
                      executable,
                  }: Picked| {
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
