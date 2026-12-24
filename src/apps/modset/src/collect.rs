//! Every file a set of packages installs.

use crate::archive::{self, Picked};
use crate::bps;
use crate::choice::{Choice, Choices};
use crate::content::{self, Content};
use crate::dest::{self, Dest};
use crate::digest::{self, Digest};
use crate::dirs;
use crate::download;
use crate::folder;
use crate::git_files;
use crate::link::Link;
use crate::manifest::{Origin, OwnFiles, Source, SourcePlace, Variant};
use crate::over::{self, Claim, Replaced};
use crate::package_id::PackageId;
use crate::platform::{AllChosen, Chosen};
use crate::rel_path::RelPath;
use crate::unpack::Archive;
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
    pub content: Content,
}

pub type WantedFiles = BTreeMap<Dest, Wanted>;

pub struct Collected {
    pub wanted: WantedFiles,
    /// Files that aren't used, as the set has another mod's go over them.
    pub replaced: Replaced,
}

pub fn files(
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<Collected> {
    by_hand(packages, choices)?;
    let mut claims: BTreeMap<Dest, Vec<Claim>> = BTreeMap::new();
    for (id, chosen) in packages {
        let choice = choices.get(id);
        if choice.is_some_and(|choice| choice.external) {
            continue;
        }
        let mirror = choice.and_then(|choice| choice.source.as_ref());
        for (path, wanted) in
            package_files(chosen, mirror, exe_dir).with_context(|| format!("package {id}"))?
        {
            let claim = Claim {
                by: id,
                path: path.clone(),
                file: wanted,
            };
            claims.entry(path).or_default().push(claim);
        }
    }
    let mut all = over::settle(claims, choices)?;
    patch(&mut all.wanted, packages, exe_dir, choices)?;
    Ok(all)
}

/// Stops if there are downloads that only the player can get, and says which, all at once.
fn by_hand(packages: &AllChosen, choices: &Choices) -> Result<()> {
    let mut pages = Vec::new();
    for (id, chosen) in packages {
        let theirs = |choice: &Choice| choice.external || choice.source.is_some();
        if choices.get(id).is_some_and(theirs) {
            continue;
        }
        for source in chosen.parts.iter().filter_map(|part| part.source.as_ref()) {
            if let SourcePlace::Page(page) = &source.place
                && !download::have(&source.sha256)?
            {
                let sha256 = &source.sha256;
                pages.push(format!("\n  {page}\n    for {id}, sha256 {sha256}"));
            }
        }
    }
    if pages.is_empty() {
        return Ok(());
    }
    let dir = dirs::manual()?;
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    bail!(
        "download these yourself, and put them in {} as they are:{}\n\
         If one is there already, it's another version than the package is for.",
        dir.display(),
        pages.concat()
    )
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
        .flat_map(|(_, chosen)| &chosen.parts)
        .flat_map(|part| part.files.values())
        .map(|path| dest::resolve(path, exe_dir))
        .collect()
}

/// Files that a package the player installed themselves would have, but aren't there.
pub fn missing(
    chosen: &Chosen,
    exe_dir: Option<&RelPath>,
    exists: impl Fn(&Dest) -> bool,
) -> Result<Vec<Dest>> {
    let named = chosen.parts.iter().flat_map(|part| part.files.values());
    let dests = named
        .map(|path| dest::resolve(path, exe_dir))
        .collect::<Result<Vec<_>>>()?;
    Ok(dests.into_iter().filter(|dest| !exists(dest)).collect())
}

fn archive(source: &Source, mirror: Option<&Link>) -> Result<Vec<u8>> {
    match (mirror, &source.place) {
        (Some(url), _) | (None, SourcePlace::Url(url)) => download::archive(url, &source.sha256),
        (None, SourcePlace::Page(page)) => download::keep(&source.sha256, page, || {
            bail!("only the player can download it")
        }),
    }
}

fn shipped(chosen: &Chosen, part: &Variant, mirror: Option<&Link>) -> Result<Vec<Picked>> {
    let Variant { files, source, .. } = part;
    match source {
        Some(source) => archive::pick(
            &Archive::new(archive(source, mirror)?),
            &RelPath::folder(),
            files,
        ),
        None => own(chosen, files),
    }
}

/// Files in the package itself.
fn own(chosen: &Chosen, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    match &chosen.package.origin {
        _ if files.is_empty() => Ok(Vec::new()),
        Origin::Local(folder) => folder::pick(folder, files),
        Origin::Download { files: own, .. } => match own {
            OwnFiles::Archive(own) => archive::pick(&own.bytes, &own.root, files),
            OwnFiles::Git(folder, commit) => git_files::pick(folder, commit, files),
            OwnFiles::Nowhere => bail!("it's only a modset.toml, so it has no files of its own"),
        },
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
        let mut patches = BTreeMap::new();
        for (path, patch) in chosen.parts.iter().flat_map(|part| &part.patches) {
            let dest = dest::resolve(path, exe_dir).with_context(|| format!("package {id}"))?;
            patches.insert(dest, patch);
        }
        for (dest, patch) in patches {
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
                .into_iter()
                .next()
                .context("it isn't in the package")
                .with_context(context)?;
            let patch = content::into_bytes(patch.content)?;
            let original = content::into_bytes(file.content.clone())?;
            let patched = bps::apply(&patch, &original).with_context(context)?;
            file.sha256 = digest::of(&patched);
            file.content = Content::Here(patched);
        }
    }
    Ok(())
}

fn package_files(
    chosen: &Chosen,
    mirror: Option<&Link>,
    exe_dir: Option<&RelPath>,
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
        let dest = dest::resolve(&path, exe_dir)?;
        Ok((
            dest,
            Wanted {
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
