//! The newest of what's in a set, but only where that's really something else.

use crate::git::{self, Repo};
use crate::git_folder::GitFolder;
use crate::git_history;
use crate::git_object::ObjectId;
use crate::lock::{self, Locked};
use crate::package_id::PackageId;
use crate::pick::{self, Picked};
use crate::set_name::SetName;
use anyhow::Result;
use std::path::Path;

/// `now` is what the set has, and `undone` what the player went back from, which it doesn't get again.
pub fn pick(config: &Path, set: &SetName, now: &[Locked], undone: &[Locked]) -> Result<Picked> {
    let newest = pick::set(config, set, &[])?;
    let mut keep = settle(&newest.lock.packages, now, undone, is_same);
    if keep == newest.lock.packages {
        return Ok(newest);
    }
    // An older one can need what the newest doesn't.
    let others = now
        .iter()
        .filter(|was| lock::get(&newest.lock.packages, &was.name).is_none());
    keep.extend(others.cloned());
    pick::set(config, set, &keep)
}

/// The new ones, except where `now` has the same thing already.
pub fn unless_same(newest: &[Locked], now: &[Locked]) -> Vec<Locked> {
    settle(newest, now, &[], is_same)
}

fn settle(
    newest: &[Locked],
    now: &[Locked],
    undone: &[Locked],
    is_same: impl Fn(&Locked, &Locked) -> bool,
) -> Vec<Locked> {
    let one = |new: &Locked| {
        let was = lock::get(now, &new.name).filter(|was| was.from == new.from);
        let is_undone = || undone.iter().any(|old| is_same(old, new));
        match was {
            Some(was) if is_same(was, new) || is_undone() => was.clone(),
            Some(_) | None => new.clone(),
        }
    };
    newest.iter().map(one).collect()
}

/// A repo has a new commit for anything in it, so that alone doesn't make a package another one.
pub fn is_same(a: &Locked, b: &Locked) -> bool {
    if a.name != b.name || a.from != b.from {
        return false;
    }
    match a.from.as_ref().unwrap_or(&a.name) {
        _ if a.commit == b.commit => true,
        PackageId::Git(folder) => has_same_files(folder, &a.commit, &b.commit),
        PackageId::Set(_) | PackageId::GameIn(_) => false,
    }
}

/// Whether `new` was made from `old`. No, if there's no telling.
pub fn has(new: &Locked, old: &Locked) -> bool {
    let place = |its: &Locked| its.from.clone().unwrap_or_else(|| its.name.clone());
    match (place(new), place(old)) {
        (PackageId::Git(new_in), PackageId::Git(old_in)) if new_in.repo() == old_in.repo() => {
            git_history::has(new_in.repo(), &new.commit, &old.commit).unwrap_or(false)
        }
        _ => false,
    }
}

/// No, if there's no telling, like when a commit is gone.
fn has_same_files(folder: &GitFolder, a: &ObjectId, b: &ObjectId) -> bool {
    let repo = Repo::new(folder.repo());
    let files = |commit| git::folder(&repo, folder, commit);
    matches!((files(a), files(b)), (Ok(a), Ok(b)) if a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locked(name: &str, version: u8) -> Result<Locked> {
        Ok(toml::from_str(&format!(
            "name = 'git+https://a/r#{name}'
commit = '{version:040}'"
        ))?)
    }

    #[test]
    fn leaves_out_what_was_undone() -> Result<()> {
        let now = [locked("bad", 1)?, locked("good", 1)?, locked("gone", 1)?];
        let newest = [locked("bad", 2)?, locked("good", 2)?];
        let undone = [locked("bad", 2)?];
        let settled = settle(&newest, &now, &undone, |a, b| a == b);
        assert_eq!(settled, [locked("bad", 1)?, locked("good", 2)?]);
        let fixed = [locked("bad", 3)?];
        let settled = settle(&fixed, &now, &undone, |a, b| a == b);
        assert_eq!(settled.first(), fixed.first());
        Ok(())
    }

    #[test]
    fn another_commit_alone_is_not_newer() -> Result<()> {
        let now = [locked("a", 1)?];
        let new = [locked("a", 2)?];
        assert_eq!(settle(&new, &now, &[], |a, b| a.name == b.name), now);
        assert_eq!(settle(&new, &now, &[], |a, b| a == b), new);
        assert!(!is_same(&locked("a", 1)?, &locked("b", 1)?));
        Ok(())
    }
}
