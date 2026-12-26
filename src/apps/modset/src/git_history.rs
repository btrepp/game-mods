//! Which commits came before which, going by git itself rather than by their dates.

use crate::git::{self, Repo};
use crate::git_object::{self, ObjectId};
use crate::git_pack;
use crate::link::Link;
use anyhow::Result;
use std::collections::BTreeMap;

/// Those after `old`, up to `new`. The oldest first, and a merge counts as one.
pub fn since(repo: &Link, old: &ObjectId, new: &ObjectId) -> Result<Vec<ObjectId>> {
    let objects = git_pack::objects(&missing(repo, new, old)?)?;
    let mut commits = BTreeMap::new();
    for commit in objects {
        git::keep(&commit.id, &commit.bytes)?;
        commits.insert(commit.id.to_string(), commit.bytes);
    }
    line(&commits, new)
}

/// From `new` back, for as long as they're there.
fn line(commits: &BTreeMap<String, Vec<u8>>, new: &ObjectId) -> Result<Vec<ObjectId>> {
    let (mut line, mut at) = (Vec::new(), Some(new.clone()));
    while let Some(id) = at.take() {
        if let Some(commit) = commits.get(&id.to_string()) {
            at = git_object::parent(commit)?;
            line.push(id);
        }
    }
    line.reverse();
    Ok(line)
}

/// A pack of the commits in `want` that aren't in `have`.
fn missing(repo: &Link, want: &ObjectId, have: &ObjectId) -> Result<Vec<u8>> {
    let (want, have) = (format!("want {want}"), format!("have {have}"));
    let args = [&*want, &have, "filter tree:0", "done"];
    git::pack(&Repo::new(repo), &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_first_parent() -> Result<()> {
        let id = |n: u8| ObjectId::try_from(format!("{n:040}"));
        let commit = |parents: &[u8]| {
            let parents = parents.iter().map(|n| format!("parent {n:040}\n"));
            let parents: String = parents.collect();
            format!("tree {:040}\n{parents}author x\n\nparent of all", 0).into_bytes()
        };
        // 4 merges 3 into 2, and 1 is what we had.
        let commits = [(2, commit(&[1])), (3, commit(&[1])), (4, commit(&[2, 3]))];
        let commits = commits
            .into_iter()
            .map(|(n, c)| Ok((id(n)?.to_string(), c)));
        let commits = commits.collect::<Result<_>>()?;
        assert_eq!(line(&commits, &id(4)?)?, [id(2)?, id(4)?]);
        assert!(line(&commits, &id(1)?)?.is_empty());
        assert_eq!(git_object::parent(&commit(&[]))?, None);
        Ok(())
    }
}
