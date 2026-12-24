//! Every file a set of packages installs.

use crate::archive::{self, Picked};
use crate::bps;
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
    patch(&mut all, packages, exe_dir, choices)?;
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
    match source {
        Some(source) => archive::pick(&archive(source, mirror)?, &RelPath::folder(), files),
        None if mirror.is_some() => bail!("it has no separate download to give a source for"),
        None => own(chosen, files),
    }
}

/// Files in the package itself.
fn own(chosen: &Chosen, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    match &chosen.package.origin {
        _ if files.is_empty() => Ok(Vec::new()),
        Origin::Local(folder) => folder::pick(folder, files),
        Origin::Download {
            archive: Some(own), ..
        } => archive::pick(&own.bytes, &own.root, files),
        Origin::Download { archive: None, .. } => {
            bail!("it's only a modset.toml, so it has no files of its own")
        }
    }
}

/// Changes files that are about to be installed, whichever package they're from.
fn patch(
    all: &mut WantedFiles,
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<()> {
    let mut from: BTreeMap<Dest, &PackageId> = BTreeMap::new();
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            continue;
        }
        for (path, patch) in &chosen.variant.patches {
            let dest = dest::resolve(path, exe_dir).with_context(|| format!("package {id}"))?;
            if let Some(other) = from.insert(dest.clone(), id) {
                bail!("{other} and {id} both patch {dest}");
            }
            let context = || format!("{id}'s patch for {dest}");
            let file = all
                .get_mut(&dest)
                .context("no package installs that file, and modset doesn't patch the game's own")
                .with_context(context)?;
            let patch = own(chosen, &BTreeMap::from([(patch.clone(), patch.clone())]))?;
            let patch = patch
                .first()
                .context("it isn't in the package")
                .with_context(context)?;
            file.bytes = bps::apply(&patch.bytes, &file.bytes).with_context(context)?;
            file.sha256 = digest::of(&file.bytes);
        }
    }
    Ok(())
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
