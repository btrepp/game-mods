//! What has to change for the game folder to match. Pure: it only compares contents.

use crate::collect::{Kind, Wanted, WantedFiles};
use crate::content::{self, Content};
use crate::copies::Copies;
use crate::dest::Dest;
use crate::digest::{self, Digest};
use crate::hide::Hiding;
use crate::settings::{self, Change, Fixed, Path, Values};
use crate::state::{Owned, OwnedFiles, Setting, State, is_untouched, owned};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct Plan {
    pub write: Vec<(Dest, Wanted)>,
    pub edit: Vec<Edit>,
    pub remove: Vec<Dest>,
    /// No longer wanted, but changed since modset wrote them.
    pub left_behind: Vec<Dest>,
    /// In the way: not modset's, or changed since.
    pub blocked: Vec<Dest>,
    /// The game's own files to move. `make` leaves this empty.
    pub hiding: Hiding,
    /// Copies to take away first, as the game's own file is what counts now.
    pub stale: BTreeSet<Dest>,
    /// The copies there are afterwards. `make` leaves both of these empty too.
    pub copies: Copies,
    /// What modset owns afterwards.
    pub owned: OwnedFiles,
    /// The settings to put back later.
    pub settings: Vec<Setting>,
}

/// Settings to change in a file that's there.
#[derive(Debug)]
pub struct Edit {
    pub path: Dest,
    pub bytes: Vec<u8>,
    pub changes: Vec<Change>,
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
    state: &State,
    on_disk: impl Fn(&Dest) -> Result<Option<Content>>,
) -> Result<Plan> {
    let mut plan = Plan::default();
    let mut dropped = dropped(&state.settings, settings);
    for (path, was) in state
        .files
        .iter()
        .filter(|(path, _)| !wanted.contains_key(path))
    {
        match on_disk(path)? {
            Some(now) if is_untouched(was, &content::digest(&now)?) => {
                dropped.remove(path);
                plan.remove.push(path.clone());
            }
            Some(_) => plan.left_behind.push(path.clone()),
            None => {}
        }
    }
    for (path, file) in wanted {
        let (was, now) = (state.files.get(&path), on_disk(&path)?);
        let undo = dropped.remove(&path).unwrap_or_default();
        let sum = now.as_ref().map(content::digest).transpose()?;
        let still_owned = match judge(&file, was, sum.as_ref()) {
            Verdict::Write => {
                let entry = ownership(&file);
                if file.kind == Kind::Default {
                    plan.settings
                        .extend(remember(&path, settings, None, &state.settings));
                }
                plan.write.push((path.clone(), file));
                Some(entry)
            }
            Verdict::Keep(entry) => entry,
            Verdict::Settings => {
                let now = now
                    .map(content::into_bytes)
                    .transpose()?
                    .unwrap_or_default();
                let edit = edit(&path, &undo, settings.get(&path), &now)?;
                plan.settings
                    .extend(remember(&path, settings, Some(&edit), &state.settings));
                let entry = after_edit(was, &now, &edit);
                plan.edit
                    .extend(Some(edit).filter(|edit| !edit.changes.is_empty()));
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
    for (path, undo) in dropped {
        if let Some(now) = on_disk(&path)? {
            let edit = edit(&path, &undo, None, &content::into_bytes(now)?)?;
            plan.edit
                .extend(Some(edit).filter(|edit| !edit.changes.is_empty()));
        }
    }
    Ok(plan)
}

/// Settings modset made that nothing asks for now.
fn dropped<'a>(made: &'a [Setting], settings: &Fixed) -> BTreeMap<Dest, Vec<&'a Setting>> {
    let mut all: BTreeMap<Dest, Vec<&Setting>> = BTreeMap::new();
    for setting in made {
        if !settings
            .get(&setting.file)
            .is_some_and(|file| file.values.contains_key(&setting.path))
        {
            all.entry(setting.file.clone()).or_default().push(setting);
        }
    }
    all
}

/// What to put back later in a file that's being edited, or is new (`edit` is `None`).
fn remember(path: &Dest, settings: &Fixed, edit: Option<&Edit>, made: &[Setting]) -> Vec<Setting> {
    let Some(Values { format, values }) = settings.get(path) else {
        return Vec::new();
    };
    let one = |(name, value): (&Path, &String)| {
        let value = value.clone();
        // There can be two, if modset was interrupted between them.
        let made_it = |value: &str| {
            let mut made = made.iter();
            made.find(|s| s.file == *path && s.path == *name && s.value == value)
        };
        let change = |edit: &Edit| {
            let found = edit.changes.iter().find(|c| c.path == *name);
            found.map(|change| change.from.clone())
        };
        let was = match edit.map(change) {
            None => None,
            // Modset's own older value: what was there before that still counts.
            Some(Some(from)) => match from.as_deref().and_then(made_it) {
                Some(before) => before.was.clone(),
                None => from,
            },
            Some(None) => return made_it(&value).cloned(),
        };
        Some(Setting {
            file: path.clone(),
            format: *format,
            path: name.clone(),
            value,
            was,
        })
    };
    values.iter().filter_map(one).collect()
}

fn judge(file: &Wanted, owned: Option<&Owned>, on_disk: Option<&Digest>) -> Verdict {
    match (on_disk, file.kind) {
        (None, _) => Verdict::Write,
        (Some(_), Kind::Default) => Verdict::Settings,
        (Some(now), _) if *now == file.sha256 => Verdict::Keep(owned.map(|_| ownership(file))),
        (Some(now), _) if owned.is_some_and(|o| is_untouched(o, now)) => Verdict::Write,
        (Some(_), Kind::ShippedSettings) if owned.is_some() => Verdict::Settings,
        (Some(_), Kind::Shipped | Kind::ShippedSettings) => Verdict::Blocked,
    }
}

/// Puts back `undo`, then makes the settings there are now.
fn edit(path: &Dest, undo: &[&Setting], file: Option<&Values>, now: &[u8]) -> Result<Edit> {
    let context = || format!("settings for {path}");
    let (mut bytes, mut changes) = settings::restore(undo, now).with_context(context)?;
    if let Some(file) = file {
        let (after, more) = settings::apply(file, &bytes).with_context(context)?;
        bytes = after;
        changes.extend(more);
    }
    Ok(Edit {
        path: path.clone(),
        bytes,
        changes,
    })
}

/// An untouched file stays untouched if only modset edits it, so it can still be removed.
fn after_edit(was: Option<&Owned>, now: &[u8], edit: &Edit) -> Option<Owned> {
    let was = was?;
    if is_untouched(was, &digest::of(now)) {
        return Some(owned(digest::of(&edit.bytes)));
    }
    Some(was.clone())
}

fn ownership(file: &Wanted) -> Owned {
    owned(file.sha256.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Origin, Package};
    use crate::resolve::Packages;
    use crate::state;

    /// The settings of one mod that has this settings file.
    fn fixed(config: &str, settings: &str) -> Result<Fixed> {
        let settings = settings.replace("[S]", "[values.self.f.S]");
        let manifest = toml::from_str(&format!(
            "description = ''\nplatform.any = {{}}\nsettings.f = {{ path = '{config}', format = 'ini' }}\n{settings}"
        ))?;
        let package = Package {
            origin: Origin::Local("".into()),
            manifest,
        };
        let id = "github:t/mod".to_owned().try_into()?;
        settings::merge(&Packages::from([(id, package)]), None)
    }

    fn path() -> Result<Dest> {
        Dest::try_from("a.dll".to_owned())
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
                    content: Content::Here(bytes),
                },
            );
        }
        let mut had = OwnedFiles::new();
        if let Some(text) = owned {
            had.insert(path()?, state::owned(digest::of(text.as_bytes())));
        }
        let state = State {
            files: had,
            ..State::default()
        };
        make(wanted, &Fixed::new(), &state, |_| {
            Ok(disk.map(|text| Content::Here(text.as_bytes().to_vec())))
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
    fn shipped_settings_keep_the_players_edits() -> Result<()> {
        let new = Some(("new", Kind::ShippedSettings));
        assert_eq!(
            counts(&plan(new, Some("old"), Some("old"))?),
            (1, 0, 0, 0, 1),
            "update"
        );
        assert_eq!(
            counts(&plan(new, Some("old"), Some("edited"))?),
            (0, 0, 0, 0, 1),
            "edited"
        );
        assert_eq!(
            counts(&plan(new, None, Some("theirs"))?),
            (0, 0, 0, 1, 0),
            "someone else's file"
        );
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
        let settings = fixed("a.cfg", "[S]\nk = 2")?;
        let path = Dest::try_from("a.cfg".to_owned())?;
        let run = |disk: Option<&str>, owned: Option<&str>| -> Result<Plan> {
            let mut wanted = WantedFiles::new();
            settings::overlay(&settings, &mut wanted)?;
            let had = owned.map(|text| (path.clone(), state::owned(digest::of(text.as_bytes()))));
            let state = State {
                files: had.into_iter().collect(),
                ..State::default()
            };
            make(wanted, &settings, &state, |_| {
                Ok(disk.map(|t| Content::Here(t.as_bytes().to_vec())))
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

    #[test]
    fn puts_settings_back() -> Result<()> {
        let path = Dest::try_from("%LOCALAPPDATA%/a.ini".to_owned())?;
        // Runs once over `disk`, and gives the file and the state afterwards.
        let run = |list: &str, disk: &str, state: &State| -> Result<(String, State)> {
            let (settings, mut wanted) = (fixed("%LOCALAPPDATA%/a.ini", list)?, WantedFiles::new());
            settings::overlay(&settings, &mut wanted)?;
            let plan = make(wanted, &settings, state, |_| {
                Ok(Some(Content::Here(disk.as_bytes().to_vec())))
            })?;
            let text = plan
                .edit
                .first()
                .map(|e| String::from_utf8_lossy(&e.bytes).into_owned());
            let files = plan.owned;
            let after = State {
                files,
                settings: plan.settings,
                ..State::default()
            };
            Ok((text.unwrap_or_else(|| disk.to_owned()), after))
        };
        let original = "[S]\r\nk=1\r\nmine=1\r\n";
        let two = "[S]\nk = 2\nnew = 5";
        let (text, state) = run(two, original, &State::default())?;
        assert_eq!(text, "[S]\r\nk=2\r\nmine=1\r\nnew=5\r\n");
        assert!(state.settings.iter().all(|s| s.file == path));
        assert_eq!(
            run("", &text, &state)?,
            (original.to_owned(), State::default())
        );
        let (again, same) = run(two, &text, &state)?;
        assert_eq!((again, &same), (text.clone(), &state), "nothing to do");
        let (text, state) = run("[S]\nk = 3", &text, &state)?;
        assert_eq!(text, "[S]\r\nk=3\r\nmine=1\r\n", "one changed, one dropped");
        assert_eq!(
            run("", &text, &state)?.0,
            original,
            "the first value, not modset's 2"
        );
        let theirs = text.replace("k=3", "k=9");
        assert_eq!(
            run("", &theirs, &state)?.0,
            theirs,
            "the player changed it since"
        );
        Ok(())
    }
}
