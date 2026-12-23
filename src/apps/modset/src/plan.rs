//! What has to change for the game folder to match. Pure: it only compares contents.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::digest;
use crate::rel_path::RelPath;
use crate::settings::{self, Fixed};
use crate::state::{Owned, OwnedFiles};
use anyhow::{Context, Result};

#[derive(Debug, Default)]
pub struct Plan {
    pub write: Vec<(RelPath, Wanted)>,
    pub edit: Vec<Edit>,
    pub remove: Vec<RelPath>,
    /// No longer wanted, but changed since modset wrote them.
    pub left_behind: Vec<RelPath>,
    /// In the way: not modset's, or changed since.
    pub blocked: Vec<RelPath>,
    /// What modset owns afterwards.
    pub owned: OwnedFiles,
}

/// Settings to change in a file that's there.
#[derive(Debug)]
pub struct Edit {
    pub path: RelPath,
    pub bytes: Vec<u8>,
    /// A line about each setting.
    pub changes: Vec<String>,
}

enum Verdict {
    Write,
    /// Already as wanted; still modset's if it was.
    Keep(Option<Owned>),
    /// A settings file that's there, which may need edits.
    Settings,
    Blocked,
}

pub fn make(
    wanted: WantedFiles,
    settings: &Fixed,
    owned: &OwnedFiles,
    on_disk: impl Fn(&RelPath) -> Result<Option<Vec<u8>>>,
) -> Result<Plan> {
    let mut plan = Plan::default();
    for (path, was) in owned.iter().filter(|(path, _)| !wanted.contains_key(path)) {
        match on_disk(path)? {
            Some(now) if digest::of(&now) == was.sha256 => plan.remove.push(path.clone()),
            Some(_) => plan.left_behind.push(path.clone()),
            None => {}
        }
    }
    for (path, file) in wanted {
        let (was, now) = (owned.get(&path), on_disk(&path)?);
        let still_owned = match judge(&file, was, now.as_deref()) {
            Verdict::Write => {
                let entry = ownership(&file);
                plan.write.push((path.clone(), file));
                Some(entry)
            }
            Verdict::Keep(entry) => entry,
            Verdict::Settings => {
                let now = now.unwrap_or_default();
                let edit =
                    edit(&path, settings, &now).with_context(|| format!("settings for {path}"))?;
                let entry = after_edit(was, &now, edit.as_ref());
                plan.edit.extend(edit);
                entry
            }
            Verdict::Blocked => {
                plan.blocked.push(path.clone());
                None
            }
        };
        if let Some(entry) = still_owned {
            plan.owned.insert(path, entry);
        }
    }
    Ok(plan)
}

fn judge(file: &Wanted, owned: Option<&Owned>, on_disk: Option<&[u8]>) -> Verdict {
    match (on_disk.map(digest::of), file.kind) {
        (None, Kind::Shipped | Kind::Default) => Verdict::Write,
        (Some(_), Kind::Default) => Verdict::Settings,
        (Some(now), Kind::Shipped) if now == file.sha256 => {
            Verdict::Keep(owned.map(|_| ownership(file)))
        }
        (Some(now), Kind::Shipped) if owned.is_some_and(|o| o.sha256 == now) => Verdict::Write,
        (Some(_), Kind::Shipped) => Verdict::Blocked,
    }
}

fn edit(path: &RelPath, settings: &Fixed, now: &[u8]) -> Result<Option<Edit>> {
    let Some(file) = settings.get(path) else {
        return Ok(None);
    };
    let (bytes, changes) = settings::apply(file, now)?;
    Ok((!changes.is_empty()).then(|| Edit {
        path: path.clone(),
        bytes,
        changes,
    }))
}

/// An untouched file stays untouched if only modset edits it, so it can still be removed.
fn after_edit(was: Option<&Owned>, now: &[u8], edit: Option<&Edit>) -> Option<Owned> {
    match (was, edit) {
        (Some(was), Some(edit)) if was.sha256 == digest::of(now) => Some(Owned {
            sha256: digest::of(&edit.bytes),
        }),
        (was, _) => was.cloned(),
    }
}

fn ownership(file: &Wanted) -> Owned {
    Owned {
        sha256: file.sha256.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolve::Packages;

    fn path() -> Result<RelPath> {
        RelPath::try_from("a.dll".to_owned())
    }

    fn plan(want: Option<(&str, Kind)>, owned: Option<&str>, disk: Option<&str>) -> Result<Plan> {
        let mut wanted = WantedFiles::new();
        if let Some((text, kind)) = want {
            let bytes = text.as_bytes().to_vec();
            let sha256 = digest::of(&bytes);
            wanted.insert(
                path()?,
                Wanted {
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
                    sha256: digest::of(text.as_bytes()),
                },
            );
        }
        make(wanted, &Fixed::new(), &had, |_| {
            Ok(disk.map(|text| text.as_bytes().to_vec()))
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

    #[test]
    fn edits_settings_in_place() -> Result<()> {
        let settings = settings::merge(&toml::from_str("['a.cfg'.S]\nk = 2")?, &Packages::new())?;
        let path = RelPath::try_from("a.cfg".to_owned())?;
        let run = |disk: Option<&str>, owned: Option<&str>| -> Result<Plan> {
            let mut wanted = WantedFiles::new();
            settings::overlay(&settings, &mut wanted)?;
            let had = owned.map(|text| {
                (
                    path.clone(),
                    Owned {
                        sha256: digest::of(text.as_bytes()),
                    },
                )
            });
            make(wanted, &settings, &had.into_iter().collect(), |_| {
                Ok(disk.map(|t| t.as_bytes().to_vec()))
            })
        };
        let created = run(None, None)?;
        assert_eq!((created.write.len(), created.owned.len()), (1, 1));
        let theirs = run(Some("[S]\nk = 1\nmine = 1\n"), None)?;
        let edited = theirs
            .edit
            .first()
            .map(|e| String::from_utf8_lossy(&e.bytes).into_owned());
        assert_eq!(edited.as_deref(), Some("[S]\nk = 2\nmine = 1\n"));
        assert!(theirs.owned.is_empty(), "never removed");
        assert!(
            run(Some("[S]\nk = 2\n"), None)?.edit.is_empty(),
            "nothing to do"
        );
        let ours = run(Some("[S]\nk = 1\n"), Some("[S]\nk = 1\n"))?;
        let entry = ours.owned.get(&path).map(|o| o.sha256.clone());
        assert_eq!(entry, Some(digest::of(b"[S]\nk = 2\n")), "still removable");
        Ok(())
    }
}
