//! What has to change for the game folder to match. Pure: it only compares contents.

use crate::chain::{self, Note, Step};
use crate::collect::{Kind, Wanted, WantedFiles};
use crate::content::{self, Content};
use crate::copies::Copies;
use crate::dest::Dest;
use crate::difference;
use crate::digest::{self, Digest};
use crate::game_files::{self, Changed};
use crate::hide::Hiding;
use crate::settings::Settings;
use crate::state::{Notes, Owned, OwnedFiles, State, is_untouched, owned};
use crate::tools::Tool;
use anyhow::{Context, Result, bail};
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
    /// Those of `blocked` that modset wrote, and somebody changed since.
    pub touched: BTreeSet<Dest>,
    /// The game's own files to move. `make` leaves this empty.
    pub hiding: Hiding,
    /// Copies to take away first, as the game's own file is what counts now.
    pub stale: BTreeSet<Dest>,
    /// The copies there are afterwards. `make` leaves both of these empty too.
    pub copies: Copies,
    /// The originals to keep before `write` puts a changed copy there. Only if mods aren't layered.
    pub keep: Vec<Dest>,
    /// Those to put back, now that nothing changes them. `make` leaves this empty.
    pub restore: Vec<Dest>,
    /// The game's own files that modset has a changed copy of afterwards.
    pub changed: Changed,
    /// What modset owns afterwards.
    pub owned: OwnedFiles,
    /// For putting settings back later.
    pub notes: Notes,
}

/// Settings to change in a file that's there.
#[derive(Debug)]
pub struct Edit {
    pub path: Dest,
    pub bytes: Vec<u8>,
    /// The lines that change, for the player. None if nothing does.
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
    settings: &Settings,
    state: &State,
    tool: &dyn Fn(&Digest) -> Result<Tool>,
    on_disk: impl Fn(&Dest) -> Result<Option<Content>>,
) -> Result<Plan> {
    let mut plan = Plan::default();
    // What's to undo in files that nothing sets anything in now.
    let mut dropped: BTreeMap<&Dest, &Vec<Note>> = state.notes.iter().collect();
    dropped.retain(|path, _| !settings.contains_key(path));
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
        dropped.remove(&path);
        let is_changed = file.over.is_some();
        if !is_changed && state.changed.contains(&path) {
            bail!(
                "mods edited the game's own {path}, and now one has something else for it. {}",
                game_files::START_OVER
            );
        }
        let steps = settings.get(&path).map(Vec::as_slice).unwrap_or_default();
        let sum = now.as_ref().map(content::digest).transpose()?;
        let still_owned = match judge(&file, was, sum.as_ref()) {
            Verdict::Write => {
                let entry = ownership(&file);
                if file.kind == Kind::Default {
                    let nothing = Content::Here(Vec::new());
                    remember(&mut plan, &path, chain::run(steps, &nothing)?.1);
                }
                if game_files::is_original(&file, sum.as_ref()) {
                    plan.keep.push(path.clone());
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
                let made = state.notes.get(&path).map(Vec::as_slice);
                let made = made.unwrap_or_default();
                let (edit, notes) = edit(&path, made, steps, &now, tool)?;
                remember(&mut plan, &path, notes);
                let entry = after_edit(was, &now, &edit);
                plan.edit
                    .extend(Some(edit).filter(|edit| !edit.changes.is_empty()));
                entry
            }
            Verdict::Blocked => {
                plan.blocked.push(path.clone());
                if was.is_some() {
                    plan.touched.insert(path.clone());
                }
                None
            }
        };
        if let Some(entry) = still_owned {
            if is_changed {
                plan.changed.insert(path.clone());
            }
            plan.owned.insert(path, entry);
        }
    }
    for (path, undo) in dropped {
        if let Some(now) = on_disk(path)? {
            let (edit, _) = edit(path, undo, &[], &content::into_bytes(now)?, tool)?;
            plan.edit
                .extend(Some(edit).filter(|edit| !edit.changes.is_empty()));
        }
    }
    Ok(plan)
}

fn remember(plan: &mut Plan, path: &Dest, notes: Vec<Note>) {
    if notes.iter().any(|note| !note.note.is_empty()) {
        plan.notes.insert(path.clone(), notes);
    }
}

fn judge(file: &Wanted, owned: Option<&Owned>, on_disk: Option<&Digest>) -> Verdict {
    match (on_disk, file.kind) {
        (None, _) => Verdict::Write,
        (Some(_), Kind::Default) => Verdict::Settings,
        (now, _) if game_files::is_original(file, now) => Verdict::Write,
        (Some(now), _) if *now == file.sha256 => Verdict::Keep(owned.map(|_| ownership(file))),
        (Some(now), _) if owned.is_some_and(|o| is_untouched(o, now)) => Verdict::Write,
        (Some(_), Kind::ShippedSettings) if owned.is_some() => Verdict::Settings,
        (Some(_), Kind::Shipped | Kind::ShippedSettings) => Verdict::Blocked,
    }
}

/// Undoes what was made before, then does what's asked now. All of it, as what's left of the old could
/// depend on what goes.
fn edit(
    path: &Dest,
    made: &[Note],
    steps: &[Step],
    now: &[u8],
    tool: &dyn Fn(&Digest) -> Result<Tool>,
) -> Result<(Edit, Vec<Note>)> {
    let before = Content::Here(now.to_vec());
    let edit = || {
        // Doing it over could move lines around, so not if it's all there.
        if chain::is_of(made, steps)? && content::is_same(&chain::run(steps, &before)?.0, &before)?
        {
            return Ok((before.clone(), made.to_vec()));
        }
        chain::run(steps, &chain::undo(made, &before, tool)?)
    };
    let (after, notes) = edit().with_context(|| format!("settings for {path}"))?;
    let changes = if content::is_same(&before, &after)? {
        Vec::new()
    } else {
        difference::lines(&before, &after)?
    };
    let edit = Edit {
        path: path.clone(),
        bytes: content::into_bytes(after)?,
        changes,
    };
    Ok((edit, notes))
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
    use crate::chain::tests::{lines, step};
    use crate::resolve::Packages;
    use crate::settings;
    use crate::state;

    /// What one mod sets in this file.
    fn settings(path: &Dest, asks: &str) -> Result<Settings> {
        let steps = match asks {
            "" => return Ok(Settings::new()),
            _ => vec![step("git+https://t/r#mod", asks)?],
        };
        Ok(Settings::from([(path.clone(), steps)]))
    }

    fn here(text: &str) -> Content {
        Content::Here(text.as_bytes().to_vec())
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
                    over: None,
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
        make(wanted, &Settings::new(), &state, &|_| Ok(lines()), |_| {
            Ok(disk.map(here))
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
    fn changed_copies_of_the_games_own() -> Result<()> {
        let run = |disk: Option<&str>, had: Option<&str>| -> Result<Plan> {
            let file = Wanted {
                kind: Kind::Shipped,
                executable: false,
                sha256: digest::of(b"new"),
                content: here("new"),
                over: Some(digest::of(b"game")),
            };
            let mut state = State::default();
            if let Some(had) = had {
                let had = state::owned(digest::of(had.as_bytes()));
                state.files.insert(path()?, had);
                state.changed.insert(path()?);
            }
            let wanted = WantedFiles::from([(path()?, file)]);
            let on_disk = |_: &Dest| Ok(disk.map(here));
            make(wanted, &Settings::new(), &state, &|_| Ok(lines()), on_disk)
        };
        // (written, blocked, originals to keep, changed afterwards)
        let counts = |p: Plan| {
            let (written, blocked) = (p.write.len(), p.blocked.len());
            (written, blocked, p.keep.len(), p.changed.len())
        };
        assert_eq!(counts(run(Some("game"), None)?), (1, 0, 1, 1));
        assert_eq!(counts(run(Some("new"), Some("new"))?), (0, 0, 0, 1));
        assert_eq!(counts(run(Some("old"), Some("old"))?), (1, 0, 0, 1));
        assert_eq!(counts(run(Some("game"), Some("old"))?), (1, 0, 1, 1));
        assert_eq!(counts(run(None, Some("old"))?), (1, 0, 0, 1));
        assert_eq!(counts(run(Some("theirs"), Some("old"))?), (0, 1, 0, 0));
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
        let path = Dest::try_from("a.cfg".to_owned())?;
        let settings = settings(&path, "k=2")?;
        let run = |disk: Option<&str>, owned: Option<&str>| -> Result<Plan> {
            let mut wanted = WantedFiles::new();
            settings::overlay(&Packages::new(), &settings, &mut wanted)?;
            let had = owned.map(|text| (path.clone(), state::owned(digest::of(text.as_bytes()))));
            let state = State {
                files: had.into_iter().collect(),
                ..State::default()
            };
            make(wanted, &settings, &state, &|_| Ok(lines()), |_| {
                Ok(disk.map(here))
            })
        };
        let created = run(None, None)?;
        assert_eq!((created.write.len(), created.owned.len()), (1, 1));
        assert_eq!(created.notes.len(), 1, "for once the game has changed it");
        let theirs = run(Some("k=1\nmine=1\n"), None)?;
        let edited = theirs.edit.first().map(|e| {
            (
                String::from_utf8_lossy(&e.bytes).into_owned(),
                e.changes.clone(),
            )
        });
        let (text, changes) = edited.context("no edit")?;
        assert_eq!(text, "k=2\nmine=1\n");
        assert_eq!(changes, ["  - k=1", "  + k=2"]);
        assert!(theirs.owned.is_empty(), "never removed");
        let same = run(Some("k=2\n"), None)?;
        assert!(
            same.edit.is_empty() && same.notes.is_empty(),
            "nothing to do"
        );
        let ours = run(Some("k=1\n"), Some("k=1\n"))?;
        let entry = ours.owned.get(&path).map(|o| o.sha256.clone());
        assert_eq!(entry, Some(digest::of(b"k=2\n")), "still removable");
        Ok(())
    }

    #[test]
    fn puts_settings_back() -> Result<()> {
        let path = Dest::try_from("%LOCALAPPDATA%/a.ini".to_owned())?;
        // Runs once over `disk`, and gives the file and the state afterwards.
        let run = |asks: &str, disk: &str, state: &State| -> Result<(String, State)> {
            let (settings, mut wanted) = (settings(&path, asks)?, WantedFiles::new());
            settings::overlay(&Packages::new(), &settings, &mut wanted)?;
            let on_disk = |_: &Dest| Ok(Some(here(disk)));
            let plan = make(wanted, &settings, state, &|_| Ok(lines()), on_disk)?;
            let text = plan
                .edit
                .first()
                .map(|e| String::from_utf8_lossy(&e.bytes).into_owned());
            let after = State {
                files: plan.owned,
                notes: plan.notes,
                ..State::default()
            };
            Ok((text.unwrap_or_else(|| disk.to_owned()), after))
        };
        let original = "k=1\nmine=1\n";
        let two = "k=2\nnew=5";
        let (text, state) = run(two, original, &State::default())?;
        assert_eq!(text, "k=2\nmine=1\nnew=5\n");
        assert_eq!(
            run("", &text, &state)?,
            (original.to_owned(), State::default())
        );
        let (again, same) = run(two, &text, &state)?;
        assert_eq!((again, &same), (text.clone(), &state), "nothing to do");
        let more = format!("{text}theirs=1\n");
        let (again, same) = run(two, &more, &state)?;
        assert_eq!((again, &same), (more, &state), "nor if there's more now");
        let (text, state) = run("k=3", &text, &state)?;
        assert_eq!(text, "k=3\nmine=1\n", "one changed, one dropped");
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

    #[test]
    fn puts_settings_back_after_an_interruption() -> Result<()> {
        let path = Dest::try_from("%LOCALAPPDATA%/a.ini".to_owned())?;
        let made = |asks: &str| -> Result<Vec<Note>> {
            let notes = chain::run(&[step("git+https://t/r#mod", asks)?], &here("k=1\n"))?.1;
            Ok(notes)
        };
        // What's written down before the file changes from k=2 to k=3.
        let notes = [made("k=2")?, made("k=3")?].concat();
        let state = State {
            notes: Notes::from([(path, notes)]),
            ..State::default()
        };
        for disk in ["k=2\n", "k=3\n"] {
            let on_disk = |_: &Dest| Ok(Some(here(disk)));
            let nothing = (WantedFiles::new(), Settings::new());
            let plan = make(nothing.0, &nothing.1, &state, &|_| Ok(lines()), on_disk)?;
            let text = plan.edit.first().map(|edit| edit.bytes.clone());
            assert_eq!(text.as_deref(), Some(b"k=1\n".as_slice()), "{disk}");
        }
        Ok(())
    }
}
