//! The files that a package wants from an archive.

use crate::content::Content;
use crate::rel_path::{RelPath, relocate};
use crate::unpack::{self, Archive};
use anyhow::{Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// A wanted file.
pub struct Picked {
    /// Its path in the game folder.
    pub path: RelPath,
    pub content: Content,
    pub executable: bool,
}

/// The wanted files, given where each goes in the game folder.
pub fn pick(archive: &Archive, files: &BTreeMap<RelPath, RelPath>) -> Result<Vec<Picked>> {
    let mut used = BTreeSet::new();
    let unpacked = unpack::files(archive, &mut |name| {
        let wanted = destinations(name, files)?;
        used.extend(wanted.iter().map(|(from, _)| *from));
        Ok(!wanted.is_empty())
    })?;
    if let Some(missing) = files.keys().find(|from| !used.contains(from)) {
        bail!("{missing} isn't in the archive");
    }
    let mut picked = Vec::new();
    for file in unpacked {
        let mut paths = destinations(&file.name, files)?;
        let last = paths.pop();
        let to = |path, content| Picked {
            path,
            content,
            executable: file.executable,
        };
        picked.extend(
            paths
                .into_iter()
                .map(|(_, path)| to(path, file.content.clone())),
        );
        picked.extend(last.map(|(_, path)| to(path, file.content)));
    }
    Ok(picked)
}

/// Where a file in the archive goes, by which of `files` says so.
fn destinations<'a>(
    name: &str,
    files: &'a BTreeMap<RelPath, RelPath>,
) -> Result<Vec<(&'a RelPath, RelPath)>> {
    let path = RelPath::try_from(name.to_owned())?;
    let found = files
        .iter()
        .filter_map(|(from, to)| Some((from, relocate(&path, from, to)?)));
    let found: Vec<_> = found.collect();
    match found.iter().find(|(_, dest)| dest.as_str().is_empty()) {
        Some((from, _)) => bail!("{from} is a file, so it needs a file name in the game folder"),
        None => Ok(found),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_from_every_kind() -> Result<()> {
        let files = BTreeMap::from([(
            "mod/run.sh".to_owned().try_into()?,
            "bin/go.sh".to_owned().try_into()?,
        )]);
        for archive in unpack::tests::one_of_each()? {
            let picked = pick(&archive, &files)?;
            let paths: Vec<_> = picked
                .iter()
                .map(|p| (p.path.as_str(), p.executable))
                .collect();
            assert_eq!(paths, [("bin/go.sh", true)]);
        }
        Ok(())
    }
}
