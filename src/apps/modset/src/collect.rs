//! Every file a set of packages installs.

use crate::archive::{self, Picked};
use crate::choice::Choices;
use crate::content::{self, Content};
use crate::dest::Dest;
use crate::digest::Digest;
use crate::download;
use crate::home::{self, Homes};
use crate::link::Link;
use crate::manifest::{Source, SourcePlace, Variant};
use crate::over::{self, Claim, Replaced};
use crate::own_files;
use crate::package_id::PackageId;
use crate::platform::{AllChosen, Chosen};
use crate::rel_path::RelPath;
use crate::unpack::Archive;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::fmt::Display;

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
    pub content: Content,
    /// If it's a changed copy of the game's own file, what that is.
    pub over: Option<Digest>,
}

pub type WantedFiles = BTreeMap<Dest, Wanted>;

pub struct Collected {
    pub wanted: WantedFiles,
    /// Files that aren't used, as the set has another mod's go over them.
    pub replaced: Replaced,
}

pub fn files(packages: &AllChosen, homes: &Homes, choices: &Choices) -> Result<Collected> {
    let mut claims: BTreeMap<Dest, Vec<Claim>> = BTreeMap::new();
    for (id, chosen) in packages {
        let choice = choices.get(id);
        if choice.is_some_and(|choice| choice.external) {
            continue;
        }
        let mirror = choice.and_then(|choice| choice.source.as_ref());
        for (path, wanted) in
            package_files(id, chosen, mirror, homes).with_context(|| format!("package {id}"))?
        {
            let claim = Claim {
                by: id,
                path: path.clone(),
                file: wanted,
            };
            claims.entry(path).or_default().push(claim);
        }
    }
    over::settle(claims, choices)
}

/// Files that the packages the player installed themselves should have, as far as they name them.
pub fn external(packages: &AllChosen, homes: &Homes, choices: &Choices) -> Result<Vec<Dest>> {
    packages
        .iter()
        .filter(|(id, _)| choices.get(id).is_some_and(|choice| choice.external))
        .flat_map(|(id, chosen)| chosen.parts.iter().map(move |part| (id, part)))
        .flat_map(|(id, part)| part.files.values().map(move |path| (id, path)))
        .map(|(id, path)| home::resolve(homes, id, path))
        .collect()
}

/// Files that a package the player installed themselves would have, but aren't there.
pub fn missing(
    id: &PackageId,
    chosen: &Chosen,
    homes: &Homes,
    exists: impl Fn(&Dest) -> bool,
) -> Result<Vec<Dest>> {
    let named = chosen.parts.iter().flat_map(|part| part.files.values());
    let dests = named
        .map(|path| home::resolve(homes, id, path))
        .collect::<Result<Vec<_>>>()?;
    Ok(dests.into_iter().filter(|dest| !exists(dest)).collect())
}

pub fn archive(source: &Source, mirror: Option<&Link>) -> Result<Vec<u8>> {
    match (mirror, &source.place) {
        (Some(url), _) | (None, SourcePlace::Url(url)) => download::archive(url, &source.sha256),
        (None, SourcePlace::Page(page)) => theirs(source, page),
        (None, SourcePlace::Nexus(file)) => theirs(source, file),
    }
}

fn theirs(source: &Source, place: &impl Display) -> Result<Vec<u8>> {
    download::keep(&source.sha256, place, || {
        bail!("only the player can download it")
    })
}

fn shipped(chosen: &Chosen, part: &Variant, mirror: Option<&Link>) -> Result<Vec<Picked>> {
    let Variant { files, source, .. } = part;
    match source {
        Some(source) => archive::pick(
            &Archive::new(archive(source, mirror)?),
            &RelPath::folder(),
            files,
        ),
        None => own_files::pick(chosen.package, files),
    }
}

fn package_files(
    id: &PackageId,
    chosen: &Chosen,
    mirror: Option<&Link>,
    homes: &Homes,
) -> Result<WantedFiles> {
    let sources = chosen.parts.iter().filter(|part| part.source.is_some());
    match sources.count() {
        0 if mirror.is_some() => bail!("it has no separate download to give a source for"),
        2.. if mirror.is_some() => {
            bail!("it has several downloads, so one source can't be for all")
        }
        _ => {}
    }
    let wanted = |Picked {
                      path,
                      content,
                      executable,
                  }: Picked|
     -> Result<(Dest, Wanted)> {
        let sha256 = content::digest(&content)?;
        let dest = home::resolve(homes, id, &path)?;
        Ok((
            dest,
            Wanted {
                over: None,
                kind: Kind::Shipped,
                executable,
                sha256,
                content,
            },
        ))
    };
    let mut all = WantedFiles::new();
    for part in &chosen.parts {
        let mut files = WantedFiles::new();
        for picked in shipped(chosen, part, mirror)? {
            let (path, file) = wanted(picked)?;
            if files.contains_key(&path) {
                bail!("it installs {path} twice");
            }
            files.insert(path, file);
        }
        all.append(&mut files);
    }
    Ok(all)
}
