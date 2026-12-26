//! `modset bisect`: the player says which versions of a set work, until it's clear what broke it.

use crate::app_id::AppId;
use crate::config;
use crate::game::{self, Game};
use crate::game_dir;
use crate::git;
use crate::git_history;
use crate::lock::{self, Lock, Locked};
use crate::narrow::{self, Before, Search, Try, Versions, World};
use crate::newer;
use crate::old_locks;
use crate::package_id::PackageId;
use crate::pick;
use crate::report;
use crate::set_name::SetName;
use crate::state::{self, State};
use crate::undone;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Good,
    Bad,
    /// Go back to how it was before.
    Stop,
}

/// Kept between answers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Bisect {
    start: Lock,
    search: Search,
    tried: Try,
}

/// Only changes the lock, for an apply right after. What it returns is for the player to read after that.
pub fn run(
    config: &Path,
    set: &SetName,
    answer: Option<Answer>,
    now: &Lock,
    steam: &BTreeMap<AppId, Game>,
) -> Result<String> {
    match (load(config, set)?, answer) {
        (None, None) => start(config, set, now),
        (Some(bisect), None) => {
            put(config, set, &bisect.start, &bisect.tried.versions)?;
            Ok(how_to_answer(set))
        }
        (Some(bisect), Some(Answer::Stop)) => {
            lock::save(&config::lock_file(config, set), &bisect.start)?;
            forget(config, set)?;
            Ok(format!("{set} is as it was before `modset bisect`"))
        }
        (Some(bisect), Some(answer)) => {
            check_applied(set, &bisect, steam)?;
            let Bisect {
                start,
                search,
                tried,
            } = bisect;
            let search = narrow::answered(search, tried, answer == Answer::Good);
            go_on(config, set, start, search)
        }
        (None, Some(_)) => bail!("there's nothing to answer yet: `modset bisect {set}` starts it"),
    }
}

/// Other changes would get in the way of it.
pub fn check_none(config: &Path, set: &SetName) -> Result<()> {
    if is_on(config, set) {
        bail!("`modset bisect` isn't done with it. To leave that, run `modset bisect {set} stop`");
    }
    Ok(())
}

pub fn is_on(config: &Path, set: &SetName) -> bool {
    file(config, set).exists()
}

fn start(config: &Path, set: &SetName, now: &Lock) -> Result<String> {
    if now.game.is_none() {
        bail!("it hasn't been applied yet, so there's nothing known to be broken");
    }
    let mut between = Vec::new();
    for old in old_locks::all(config, set)?.into_iter().rev() {
        let versions = lock::load(&old.file)?.packages;
        between.push(Before {
            number: old.number,
            versions,
        });
    }
    if between.is_empty() {
        bail!("it hasn't been updated yet, so there are no versions from before to try");
    }
    let search = Search {
        works: None,
        broken: now.packages.clone(),
        before: None,
        between,
    };
    go_on(config, set, now.clone(), search)
}

fn go_on(config: &Path, set: &SetName, start: Lock, search: Search) -> Result<String> {
    let left_out = Cell::new(false);
    let pick = |keep: &[Locked]| {
        let versions = versions(config, set, keep)?;
        if versions.is_none() {
            left_out.set(true);
        }
        Ok(versions)
    };
    let world = World {
        pick: &pick,
        is_same: &newer::is_same,
        after: &after,
    };
    let next = narrow::next(&search, &world)?;
    if left_out.get() {
        say!("  left out some versions that are gone, or that this modset can't read");
    }
    if let Some(tried) = next {
        say!("{set}: trying");
        report::versions(&start.packages, &tried.versions);
        put(config, set, &start, &tried.versions)?;
        let bisect = Bisect {
            start,
            search,
            tried,
        };
        save(config, set, &bisect)?;
        return Ok(how_to_answer(set));
    }
    let Some(works) = &search.works else {
        lock::save(&config::lock_file(config, set), &start)?;
        forget(config, set)?;
        return Ok(format!(
            "None of the versions that {set} had before work either, so it's back to the newest. It may be the \
             game that changed, or a mod that you added since."
        ));
    };
    let culprits = narrow::culprits(works, &search.broken, &world)?;
    finish(config, set, &start, works, search.before)?;
    Ok(found(set, works, &search.broken, &culprits))
}

/// Leaves it with what works. As with `undo`, what came after is no use to go back to.
fn finish(
    config: &Path,
    set: &SetName,
    start: &Lock,
    works: &[Locked],
    before: Option<u32>,
) -> Result<()> {
    put(config, set, start, works)?;
    undone::add(config, set, &start.packages, works)?;
    for old in old_locks::all(config, set)? {
        if before.is_some_and(|before| old.number > before) {
            std::fs::remove_file(&old.file).with_context(|| old.file.display().to_string())?;
        }
    }
    forget(config, set)
}

fn found(set: &SetName, works: &[Locked], broken: &[Locked], culprits: &[&Locked]) -> String {
    let mut text = format!("Found it. {set} works, up to this change:\n");
    let is_new =
        |its: &&Locked| lock::get(works, &its.name).is_none_or(|was| !newer::is_same(was, its));
    let changed: Vec<Locked> = broken.iter().filter(is_new).cloned().collect();
    for line in report::changes(works, &changed) {
        text.push_str(&format!("{line}\n"));
    }
    text.push_str(&format!(
        "It stays with what works until you run `modset update {set}`, or there are newer versions than those \
         you had. To keep only this one back and update the rest, put this in {set}.toml first:\n\n[override]"
    ));
    for its in culprits {
        text.push_str(&format!("\n\"{}\".at = \"{}\"", its.name, its.commit));
    }
    text
}

fn how_to_answer(set: &SetName) -> String {
    format!(
        "Play it, and then say how that went:\n  modset bisect {set} good\n  modset bisect {set} bad\n\
         Or `modset bisect {set} stop`, to go back to what you had."
    )
}

/// What the player has to play with, whichever versions it's from.
pub fn in_game(set: &SetName, lock: &Lock, steam: &BTreeMap<AppId, Game>) -> Result<Option<State>> {
    let Some(place) = lock.game.clone() else {
        return Ok(None);
    };
    let state = state::load(&game::locate(set, place, steam)?)?;
    Ok(Some(State {
        lock: None,
        ..state
    }))
}

/// An answer about something else would lead the wrong way.
fn check_applied(set: &SetName, bisect: &Bisect, steam: &BTreeMap<AppId, Game>) -> Result<()> {
    let place = bisect.start.game.clone();
    let game = game::locate(set, place.context("it's not for a game")?, steam)?;
    let state = state::load(&game)?;
    let tried = state::lock_digest(&bisect.tried.versions)?;
    if state.set.as_ref() != Some(set) || state.lock != Some(tried) {
        bail!(
            "what it's asking about isn't in the game now. `modset bisect {set}` puts it there, to play first"
        );
    }
    Ok(())
}

/// What the set comes to with these. Nothing, if they're gone or this modset can't read them.
fn versions(config: &Path, set: &SetName, keep: &[Locked]) -> Result<Option<Versions>> {
    match pick::set(config, set, keep) {
        Ok(picked) => Ok(Some(picked.lock.packages)),
        // That says nothing about the versions.
        Err(e) if is_offline(&e) => Err(e),
        Err(_) => Ok(None),
    }
}

fn is_offline(e: &anyhow::Error) -> bool {
    e.chain()
        .any(|e| matches!(e.downcast_ref(), Some(ureq::Error::Transport(_))))
}

fn after(old: &Locked, new: &Locked) -> Result<Versions> {
    let PackageId::Git(folder) = old.from.as_ref().unwrap_or(&old.name) else {
        return Ok(Versions::new());
    };
    let mut commits = git_history::since(folder.repo(), &old.commit, &new.commit)?;
    commits.pop(); // the new one
    let one = |commit| {
        Ok(Locked {
            date: Some(git::date(folder, &commit)?),
            commit,
            ..old.clone()
        })
    };
    commits.into_iter().map(one).collect()
}

fn put(config: &Path, set: &SetName, start: &Lock, versions: &[Locked]) -> Result<()> {
    let lock = Lock {
        game: start.game.clone(),
        packages: versions.to_vec(),
    };
    lock::save(&config::lock_file(config, set), &lock)
}

fn load(config: &Path, set: &SetName) -> Result<Option<Bisect>> {
    let file = file(config, set);
    match std::fs::read(&file) {
        Ok(bytes) => {
            let bisect = serde_json::from_slice(&bytes);
            Ok(Some(bisect.with_context(|| file.display().to_string())?))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| file.display().to_string()),
    }
}

fn save(config: &Path, set: &SetName, bisect: &Bisect) -> Result<()> {
    let file = file(config, set);
    game_dir::replace(&file, serde_json::to_vec_pretty(bisect)?)
        .with_context(|| file.display().to_string())
}

fn forget(config: &Path, set: &SetName) -> Result<()> {
    let file = file(config, set);
    if file.exists() {
        std::fs::remove_file(&file).with_context(|| file.display().to_string())?;
    }
    Ok(())
}

/// Next to the old locks, which have numbers for names.
fn file(config: &Path, set: &SetName) -> PathBuf {
    config::old_locks(config, set).join("bisect.json")
}
