//! Every file a set of packages installs.

use crate::archive::{self, Picked};
use crate::choice::Choices;
use crate::dest::{self, Dest};
use crate::digest::{self, Digest};
use crate::download;
use crate::folder;
use crate::link::Link;
use crate::manifest::{Origin, Source, SourcePlace, Variant};
use crate::package_id::PackageId;
use crate::platform::{AllChosen, Chosen};
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The package's own file: kept exactly as shipped.
    Shipped,
    /// A settings file from a package: the player's once they've edited it.
    ShippedSettings,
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

pub fn files(
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<WantedFiles> {
    let mut all = WantedFiles::new();
    let mut from: BTreeMap<Dest, &PackageId> = BTreeMap::new();
    for (id, chosen) in packages {
        let choice = choices.get(id);
        if choice.is_some_and(|choice| choice.external) {
            continue;
        }
        let mirror = choice.and_then(|choice| choice.source.as_ref());
        for (path, wanted) in
            package_files(chosen, mirror, exe_dir).with_context(|| format!("package {id}"))?
        {
            if let Some(other) = from.insert(path.clone(), id) {
                bail!("{other} and {id} both install {path}");
            }
            all.insert(path, wanted);
        }
    }
    Ok(all)
}

/// Files that the packages the player installed themselves should have, as far as they name them.
pub fn external(
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<Vec<Dest>> {
    packages
        .iter()
        .filter(|(id, _)| choices.get(id).is_some_and(|choice| choice.external))
        .flat_map(|(_, chosen)| chosen.variant.files.values())
        .map(|path| dest::resolve(path, exe_dir))
        .collect()
}

/// Files that a package the player installed themselves would have, but aren't there.
pub fn missing(
    variant: &Variant,
    exe_dir: Option<&RelPath>,
    exists: impl Fn(&Dest) -> bool,
) -> Result<Vec<Dest>> {
    let named = variant.files.values();
    let dests = named
        .map(|path| dest::resolve(path, exe_dir))
        .collect::<Result<Vec<_>>>()?;
    Ok(dests.into_iter().filter(|dest| !exists(dest)).collect())
}

fn archive(source: &Source, mirror: Option<&Link>) -> Result<Vec<u8>> {
    match (mirror, &source.place) {
        (Some(url), _) | (None, SourcePlace::Url(url)) => download::archive(url, &source.sha256),
        (None, SourcePlace::Page(page)) => download::keep(&source.sha256, page, || {
            bail!(
                "modset can't download this one by itself. Get it from {page}, then give this \
                 package source = \"file:///path/to/that/file\" in your set's [override]"
            )
        }),
    }
}

fn shipped(chosen: &Chosen, mirror: Option<&Link>) -> Result<Vec<Picked>> {
    let Variant { files, source, .. } = chosen.variant;
    match (source, &chosen.package.origin) {
        (Some(source), _) => archive::pick(&archive(source, mirror)?, &RelPath::folder(), files),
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
            bail!("it's only a modset.toml, so it needs a source to get its files from")
        }
    }
}

fn package_files(
    chosen: &Chosen,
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
    shipped(chosen, mirror)?.into_iter().map(wanted).collect()
}
