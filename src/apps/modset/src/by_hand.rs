//! Downloads that a person has to get, as the site wants an account. modset opens the page, and
//! goes on by itself once the file is there.

use crate::ask;
use crate::browser;
use crate::browser_downloads::{self, Seen};
use crate::choice::{Choice, Choices};
use crate::digest::Digest;
use crate::dirs;
use crate::download;
use crate::link::Link;
use crate::manifest;
use crate::manual;
use crate::package_id::PackageId;
use crate::platform::AllChosen;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::time::SystemTime;

struct Missing {
    id: PackageId,
    page: Link,
    sha256: Digest,
}

/// Sees to it that they're all there, or stops and says which aren't. Only looks for them, and
/// asks the player, with `apply`.
pub fn get(packages: &AllChosen, choices: &Choices, apply: bool) -> Result<()> {
    let mut missing = missing(packages, choices)?;
    if apply
        && !missing.is_empty()
        && let Some(folder) = browser_downloads::folder()?
    {
        let mut seen = Seen::new();
        take(&mut missing, &folder, &mut seen)?;
        if !missing.is_empty() && ask::can() && agrees(&missing) {
            wait(&mut missing, &folder, &mut seen)?;
        }
    }
    if missing.is_empty() {
        return Ok(());
    }
    let dir = dirs::manual()?;
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    bail!(
        "download these yourself, and put them in {} as they are:{}\n\
         If one is there already, it's another version than the package is for.",
        dir.display(),
        listed(&missing)
    )
}

fn missing(packages: &AllChosen, choices: &Choices) -> Result<Vec<Missing>> {
    let mut missing = Vec::new();
    for (id, chosen) in packages {
        let theirs = |choice: &Choice| choice.external || choice.source.is_some();
        if choices.get(id).is_some_and(theirs) {
            continue;
        }
        for source in chosen.parts.iter().filter_map(|part| part.source.as_ref()) {
            if let Some(page) = manifest::page(&source.place)?
                && !download::have(&source.sha256)?
            {
                missing.push(Missing {
                    id: (*id).clone(),
                    page,
                    sha256: source.sha256.clone(),
                });
            }
        }
    }
    Ok(missing)
}

fn listed(missing: &[Missing]) -> String {
    let line =
        |Missing {
             id, page, sha256, ..
         }: &Missing| { format!("\n  {page}\n    for {id}, sha256 {sha256}") };
    missing.iter().map(line).collect()
}

fn agrees(missing: &[Missing]) -> bool {
    say!("  only you can download these:{}", listed(missing));
    ask::yes("  Open the pages?")
}

/// One page at a time, so it's clear what to click.
fn wait(missing: &mut Vec<Missing>, folder: &Path, seen: &mut Seen) -> Result<()> {
    let news = browser_downloads::watch(folder)?;
    let mut opened: Option<Digest> = None;
    while let Some(next) = missing.first() {
        if opened.as_ref() != Some(&next.sha256) {
            say!("  opening {}", next.page);
            say!(
                "  download it to {}, and modset goes on by itself (Ctrl+C to stop)",
                folder.display()
            );
            if let Err(e) = browser::open(&next.page) {
                say!("  {e:#}; open it yourself");
            }
            opened = Some(next.sha256.clone());
        }
        news.recv()?;
        for other in take(missing, folder, seen)? {
            say!("  {other} isn't it; maybe it's another version");
        }
    }
    Ok(())
}

/// Keeps the ones that have come in, and gives the names of new files that are something else.
fn take(missing: &mut Vec<Missing>, folder: &Path, seen: &mut Seen) -> Result<Vec<String>> {
    let mut others = Vec::new();
    for (file, sha256) in browser_downloads::fresh(folder, seen, SystemTime::now())? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if missing.iter().any(|missing| missing.sha256 == sha256) {
            manual::add(&file, &sha256)?;
            say!("  got {name}");
            missing.retain(|missing| missing.sha256 != sha256);
        } else {
            others.push(name.into_owned());
        }
    }
    Ok(others)
}
