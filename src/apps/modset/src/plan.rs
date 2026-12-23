//! What has to change for the game folder to match. Pure: it only compares checksums.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::digest::Digest;
use crate::rel_path::RelPath;
use crate::state::{Owned, OwnedFiles};
use anyhow::Result;

#[derive(Debug, Default)]
pub struct Plan {
    pub write: Vec<(RelPath, Wanted)>,
    pub remove: Vec<RelPath>,
    /// No longer wanted, but changed since modset wrote them.
    pub left_behind: Vec<RelPath>,
    /// In the way: not modset's, or changed since.
    pub blocked: Vec<RelPath>,
    /// What modset owns afterwards.
    pub owned: OwnedFiles,
}

enum Verdict {
    Write,
    /// Already as wanted; still modset's if it was.
    Keep(Option<Owned>),
    Blocked,
}

pub fn make(
    wanted: WantedFiles,
    owned: &OwnedFiles,
    on_disk: impl Fn(&RelPath) -> Result<Option<Digest>>,
) -> Result<Plan> {
    let mut plan = Plan::default();
    for (path, was) in owned.iter().filter(|(path, _)| !wanted.contains_key(path)) {
        match on_disk(path)? {
            Some(now) if now == was.sha256 => plan.remove.push(path.clone()),
            Some(_) => plan.left_behind.push(path.clone()),
            None => {}
        }
    }
    for (path, file) in wanted {
        match judge(&file, owned.get(&path), on_disk(&path)?) {
            Verdict::Write => {
                plan.owned.insert(path.clone(), ownership(&file));
                plan.write.push((path, file));
            }
            Verdict::Keep(Some(entry)) => {
                plan.owned.insert(path, entry);
            }
            Verdict::Keep(None) => {}
            Verdict::Blocked => plan.blocked.push(path),
        }
    }
    Ok(plan)
}

fn judge(file: &Wanted, owned: Option<&Owned>, on_disk: Option<Digest>) -> Verdict {
    match (on_disk, file.kind) {
        (None, Kind::Shipped | Kind::Default) => Verdict::Write,
        (Some(_), Kind::Default) => Verdict::Keep(owned.cloned()),
        (Some(now), Kind::Shipped) if now == file.sha256 => {
            Verdict::Keep(owned.map(|_| ownership(file)))
        }
        (Some(now), Kind::Shipped) if owned.is_some_and(|o| o.sha256 == now) => Verdict::Write,
        (Some(_), Kind::Shipped) => Verdict::Blocked,
    }
}

fn ownership(file: &Wanted) -> Owned {
    Owned {
        package: file.package.clone(),
        sha256: file.sha256.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest;
    use crate::package_id::PackageId;

    fn path() -> Result<RelPath> {
        RelPath::try_from("a.dll".to_owned())
    }

    fn id() -> Result<PackageId> {
        PackageId::try_from("t/a".to_owned())
    }

    fn plan(want: Option<(&str, Kind)>, owned: Option<&str>, disk: Option<&str>) -> Result<Plan> {
        let mut wanted = WantedFiles::new();
        if let Some((text, kind)) = want {
            let bytes = text.as_bytes().to_vec();
            let sha256 = digest::of(&bytes);
            wanted.insert(
                path()?,
                Wanted {
                    package: id()?,
                    kind,
                    executable: false,
                    sha256,
                    bytes,
                },
            );
        }
        let mut had = OwnedFiles::new();
        if let Some(text) = owned {
            had.insert(
                path()?,
                Owned {
                    package: id()?,
                    sha256: digest::of(text.as_bytes()),
                },
            );
        }
        make(wanted, &had, |_| {
            Ok(disk.map(|text| digest::of(text.as_bytes())))
        })
    }

    /// (written, removed, left behind, blocked, owned afterwards)
    fn counts(p: &Plan) -> (usize, usize, usize, usize, usize) {
        (
            p.write.len(),
            p.remove.len(),
            p.left_behind.len(),
            p.blocked.len(),
            p.owned.len(),
        )
    }

    #[test]
    fn shipped_files() -> Result<()> {
        let new = Some(("new", Kind::Shipped));
        assert_eq!(counts(&plan(new, None, None)?), (1, 0, 0, 0, 1), "install");
        assert_eq!(
            counts(&plan(new, Some("new"), Some("new"))?),
            (0, 0, 0, 0, 1),
            "nothing to do"
        );
        assert_eq!(
            counts(&plan(new, Some("old"), Some("old"))?),
            (1, 0, 0, 0, 1),
            "update"
        );
        assert_eq!(
            counts(&plan(new, None, Some("new"))?),
            (0, 0, 0, 0, 0),
            "installed by hand: not ours"
        );
        assert_eq!(
            counts(&plan(new, None, Some("theirs"))?),
            (0, 0, 0, 1, 0),
            "someone else's file"
        );
        assert_eq!(
            counts(&plan(new, Some("old"), Some("edited"))?),
            (0, 0, 0, 1, 0),
            "edited"
        );
        Ok(())
    }

    #[test]
    fn settings_belong_to_the_player_once_written() -> Result<()> {
        let new = Some(("new", Kind::Default));
        assert_eq!(counts(&plan(new, None, None)?), (1, 0, 0, 0, 1));
        assert_eq!(
            counts(&plan(new, Some("old"), Some("edited"))?),
            (0, 0, 0, 0, 1)
        );
        assert_eq!(counts(&plan(new, None, Some("theirs"))?), (0, 0, 0, 0, 0));
        Ok(())
    }

    #[test]
    fn disabling() -> Result<()> {
        assert_eq!(counts(&plan(None, Some("a"), Some("a"))?), (0, 1, 0, 0, 0));
        assert_eq!(
            counts(&plan(None, Some("a"), Some("edited"))?),
            (0, 0, 1, 0, 0)
        );
        assert_eq!(counts(&plan(None, Some("a"), None)?), (0, 0, 0, 0, 0));
        assert_eq!(counts(&plan(None, None, Some("theirs"))?), (0, 0, 0, 0, 0));
        Ok(())
    }
}
