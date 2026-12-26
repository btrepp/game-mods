//! Everything that mods want done to one file. Each request goes to its tool, which gets what the one before
//! it made. modset knows who asked and who outranks whom, and nothing about what they ask for.
//!
//! A request says what has to be true of the file afterwards, so doing one again changes nothing. That's how
//! modset can tell that mods disagree, without knowing what about.

use crate::content::{self, Content};
use crate::difference;
use crate::digest::{self, Digest};
use crate::package_id::PackageId;
use crate::resolve::{self, Packages};
use crate::tools::Tool;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What a tool goes by, by name: `args` has values in JSON, and `with.…` are files. Only the tool knows what
/// they mean.
pub type Request = BTreeMap<String, Content>;

/// One request.
#[derive(Clone)]
pub struct Step {
    pub by: PackageId,
    pub tool: Tool,
    pub request: Request,
}

/// What a tool needs to undo a step.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Note {
    pub tool: Digest,
    pub request: Digest,
    /// The tool's own words. Empty if it changed nothing.
    pub note: String,
}

/// A request with only values.
pub fn args(values: &impl Serialize) -> Result<Request> {
    let values = Content::Here(serde_json::to_vec(values)?);
    Ok(Request::from([("args".to_owned(), values)]))
}

fn digest(request: &Request) -> Result<Digest> {
    let mut all = String::new();
    for (name, content) in request {
        // Quoted, so that a name can't pass for more than one.
        all.push_str(&format!("{name:?} {}\n", content::digest(content)?));
    }
    Ok(digest::of(all.as_bytes()))
}

/// In the order to do them: what a package asks for goes over what it requires asks for.
pub fn order(packages: &Packages, mut steps: Vec<Step>) -> Vec<Step> {
    let mut ordered = Vec::new();
    while !steps.is_empty() {
        let is_next = |step: &Step| {
            let mut others = steps.iter();
            !others.any(|other| resolve::outranks(packages, &step.by, &other.by))
        };
        // There's always one, as nothing outranks itself.
        let at = steps.iter().position(is_next).unwrap_or(0);
        ordered.push(steps.remove(at));
    }
    ordered
}

pub fn run<'a>(
    steps: impl IntoIterator<Item = &'a Step>,
    file: &Content,
) -> Result<(Content, Vec<Note>)> {
    let (mut file, mut notes) = (file.clone(), Vec::new());
    for Step { by, tool, request } in steps {
        let (after, note) = tool
            .editor
            .edit(&file, request)
            .with_context(|| format!("what {by} wants, with {}", tool.name))?;
        file = after;
        notes.push(Note {
            tool: tool.sha256.clone(),
            request: digest(request)?,
            note,
        });
    }
    Ok((file, notes))
}

/// Takes the steps back, the last one first. A tool leaves alone what someone else changed since.
pub fn undo(
    notes: &[Note],
    file: &Content,
    tool: &dyn Fn(&Digest) -> Result<Tool>,
) -> Result<Content> {
    let mut file = file.clone();
    for note in notes.iter().rev().filter(|note| !note.note.is_empty()) {
        file = tool(&note.tool)?.editor.undo(&file, &note.note)?;
    }
    Ok(file)
}

/// Whether these notes are of just these steps.
pub fn is_of(notes: &[Note], steps: &[Step]) -> Result<bool> {
    let mut same = notes.len() == steps.len();
    for (note, step) in notes.iter().zip(steps) {
        same = same && note.tool == step.tool.sha256 && note.request == digest(&step.request)?;
    }
    Ok(same)
}

/// Stops if packages want different things, and nothing that outranks them settles it. `made` is what
/// all the steps make.
pub fn check(packages: &Packages, steps: &[Step], made: &Content) -> Result<()> {
    let all: BTreeSet<&PackageId> = steps.iter().map(|step| &step.by).collect();
    let is_over = |a: &PackageId, b: &PackageId| resolve::outranks(packages, a, b);
    for by in &all {
        let is_equal =
            |other: &&&PackageId| other != &by && !is_over(other, by) && !is_over(by, other);
        let equals: Vec<&&PackageId> = all.iter().filter(is_equal).collect();
        let Some(first) = equals.first() else {
            continue;
        };
        // If it already has its way, or only lacks what was settled over its head, this makes the same.
        let over = steps.iter().filter(|step| is_over(&step.by, by));
        let again = run(of(steps, by), made)
            .and_then(|(again, _)| run(over, &again))
            .with_context(|| format!("{by} and {first} both change it, and don't go together"))?
            .0;
        if content::is_same(&again, made)? {
            continue;
        }
        let undoes_it = |other: &&&&PackageId| {
            let after = run(of(steps, other), &again)
                .and_then(|(after, _)| content::is_same(&after, &again));
            !after.unwrap_or(false)
        };
        let other = equals.iter().find(undoes_it).unwrap_or(first);
        bail!(
            "{by} and {other} disagree. With {by}'s say, it would be:\n{}\nto decide, set it in your set",
            difference::lines(made, &again)?.join("\n")
        );
    }
    Ok(())
}

fn of<'a>(steps: &'a [Step], by: &PackageId) -> impl Iterator<Item = &'a Step> {
    steps.iter().filter(move |step| step.by == *by)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::manifest::{Origin, Package};
    use crate::tools::Editor;
    use std::rc::Rc;

    /// Files of `key=value` lines. Requests are too, and notes have `key=new=old`.
    struct Lines;

    fn text(content: &Content) -> Result<String> {
        Ok(String::from_utf8(content::into_bytes(content.clone())?)?)
    }

    fn here(text: &str) -> Content {
        Content::Here(text.as_bytes().to_vec())
    }

    fn set(file: &str, key: &str, value: Option<&str>) -> (String, Option<String>) {
        let (mut out, mut was) = (String::new(), None);
        for line in file.lines() {
            match line.split_once('=') {
                Some((name, old)) if name == key => {
                    was = Some(old.to_owned());
                    if let Some(value) = value {
                        out.push_str(&format!("{key}={value}\n"));
                    }
                }
                Some(_) | None => out.push_str(&format!("{line}\n")),
            }
        }
        if let (None, Some(value)) = (&was, value) {
            out.push_str(&format!("{key}={value}\n"));
        }
        (out, was)
    }

    impl Editor for Lines {
        fn edit(&self, file: &Content, request: &Request) -> Result<(Content, String)> {
            let request = request.get("args").context("no args")?;
            let (mut file, mut notes) = (text(file)?, String::new());
            for line in text(request)?.lines() {
                let (key, value) = line.split_once('=').context("not a line")?;
                let (after, was) = set(&file, key, Some(value));
                if was.as_deref() != Some(value) {
                    notes.push_str(&format!("{key}={value}={}\n", was.unwrap_or_default()));
                }
                file = after;
            }
            Ok((here(&file), notes))
        }

        fn undo(&self, file: &Content, note: &str) -> Result<Content> {
            let mut file = text(file)?;
            for line in note.lines().rev() {
                let mut parts = line.splitn(3, '=');
                let mut part = || parts.next().context("not a note");
                let (key, made, was) = (part()?, part()?, part()?);
                if file.lines().any(|line| line == format!("{key}={made}")) {
                    file = set(&file, key, Some(was).filter(|was| !was.is_empty())).0;
                }
            }
            Ok(here(&file))
        }

        fn can_undo(&self) -> bool {
            true
        }
    }

    pub fn lines() -> Tool {
        Tool {
            name: "lines".to_owned(),
            sha256: digest::of(b"lines"),
            program: Rc::new(Vec::new()),
            editor: Rc::new(Lines),
        }
    }

    pub fn step(by: &str, request: &str) -> Result<Step> {
        Ok(Step {
            by: by.to_owned().try_into()?,
            tool: lines(),
            request: Request::from([("args".to_owned(), here(request))]),
        })
    }

    /// Each with what it requires.
    fn packages(all: &[(&str, &str)]) -> Result<Packages> {
        let mut packages = Packages::new();
        for (name, requires) in all {
            let requires = requires.split_whitespace();
            let requires: String = requires
                .map(|dep| format!("requires.{dep} = 'git+https://t/r#{dep}'\n"))
                .collect();
            let package = Package {
                origin: Origin::Local("".into()),
                lock: Vec::new(),
                manifest: toml::from_str(&format!("description = ''\n{requires}"))?,
            };
            packages.insert(format!("git+https://t/r#{name}").try_into()?, package);
        }
        Ok(packages)
    }

    /// `x=0`, once all of them had their say.
    fn settled(requires: &[(&str, &str)], asks: &[(&str, &str)]) -> Result<String> {
        let packages = packages(requires)?;
        let steps = asks
            .iter()
            .map(|(by, request)| step(&format!("git+https://t/r#{by}"), request));
        let steps = order(&packages, steps.collect::<Result<_>>()?);
        let made = run(&steps, &here("x=0\n"))?.0;
        check(&packages, &steps, &made)?;
        text(&made)
    }

    #[test]
    fn the_outermost_decides() -> Result<()> {
        // `a` is by itself, `b` uses `c`, and `set` has them all.
        let all = [("a", ""), ("b", "c"), ("c", ""), ("set", "a b")];
        let is = |asks: &[(&str, &str)], made: &str| -> Result<()> {
            assert_eq!(settled(&all, asks)?, made, "{asks:?}");
            Ok(())
        };
        is(&[("a", "x=1")], "x=1\n")?;
        is(&[("b", "x=1"), ("c", "x=2")], "x=1\n")?;
        is(&[("a", "x=1"), ("b", "x=1"), ("c", "x=2")], "x=1\n")?;
        is(&[("a", "y=1"), ("b", "z=1")], "x=0\ny=1\nz=1\n")?;
        is(&[("a", "x=1"), ("b", "x=2"), ("set", "x=3")], "x=3\n")?;
        is(
            &[("set", "x=3"), ("b", "x=2\ny=1"), ("a", "x=1")],
            "x=3\ny=1\n",
        )?;
        Ok(())
    }

    #[test]
    fn stops_if_nobody_decides() {
        let all = [("a", ""), ("b", "c"), ("c", ""), ("set", "a b")];
        let error = |asks: &[(&str, &str)]| {
            let error = settled(&all, asks).err();
            error.map(|e| format!("{e:#}")).unwrap_or_default()
        };
        let two = error(&[("a", "x=1"), ("b", "x=2")]);
        for part in [
            "git+https://t/r#a and git+https://t/r#b disagree",
            "- x=2",
            "+ x=1",
        ] {
            assert!(two.contains(part), "{part}: {two}");
        }
        assert!(error(&[("a", "x=1"), ("c", "x=2")]).contains("disagree"));
        // The set says something, but not about that.
        let half = error(&[("a", "x=1\ny=1"), ("b", "x=2\ny=2"), ("set", "y=3")]);
        assert!(half.contains("x=1") && !half.contains("y="), "{half}");
    }

    #[test]
    fn takes_all_of_it_back() -> Result<()> {
        let steps = [
            step("git+https://t/r#a", "x=1\ny=1")?,
            step("git+https://t/r#b", "x=2")?,
        ];
        let (made, notes) = run(&steps, &here("x=0\n"))?;
        assert_eq!(text(&made)?, "x=2\ny=1\n");
        assert!(is_of(&notes, &steps)?);
        assert!(!is_of(&notes, steps.get(..1).unwrap_or_default())?);
        let back = |file: &str| text(&undo(&notes, &here(file), &|_| Ok(lines()))?);
        assert_eq!(back("x=2\ny=1\n")?, "x=0\n");
        assert_eq!(back("x=9\ny=1\nz=1\n")?, "x=9\nz=1\n", "the player's");
        Ok(())
    }
}
