//! Changes to files that are about to be installed, whichever package they're from. Tools make them, which
//! are packages too.

use crate::chain::{self, Request, Step};
use crate::choice::Choices;
use crate::collect::{Wanted, WantedFiles};
use crate::content;
use crate::dest::Dest;
use crate::home::{self, Homes};
use crate::manifest::{Edit, Package};
use crate::own_files;
use crate::package_id::PackageId;
use crate::platform::AllChosen;
use crate::resolve::Packages;
use crate::tools::{self, Tools};
use anyhow::{Context, Result};
use std::collections::BTreeMap;

pub fn make(
    wanted: &mut WantedFiles,
    chosen: &AllChosen,
    packages: &Packages,
    tools: &mut Tools,
    homes: &Homes,
    choices: &Choices,
    original: impl Fn(&Dest) -> Result<Option<Wanted>>,
) -> Result<()> {
    for (path, steps) in steps(chosen, packages, tools, homes, choices)? {
        let mut file = match wanted.remove(&path) {
            Some(file) => file,
            None => original(&path)?.with_context(|| {
                let by: Vec<String> = steps.iter().map(|step| step.by.to_string()).collect();
                format!(
                    "{} edits {path}, but that isn't in the game, and no package installs it",
                    by.join(" and ")
                )
            })?,
        };
        let edit = || {
            let made = chain::run(&steps, &file.content)?.0;
            chain::check(packages, &steps, &made)?;
            anyhow::Ok((content::digest(&made)?, made))
        };
        (file.sha256, file.content) = edit().with_context(|| format!("edits of {path}"))?;
        // Nothing changed, so the game can keep its own.
        if file.over.as_ref() != Some(&file.sha256) {
            wanted.insert(path, file);
        }
    }
    Ok(())
}

/// By file, in the order to make them.
fn steps(
    chosen: &AllChosen,
    packages: &Packages,
    tools: &mut Tools,
    homes: &Homes,
    choices: &Choices,
) -> Result<BTreeMap<Dest, Vec<Step>>> {
    let mut all: BTreeMap<Dest, Vec<Step>> = BTreeMap::new();
    for (id, chosen) in chosen {
        if choices.get(id).is_some_and(|choice| choice.external) {
            continue;
        }
        for edit in chosen.parts.iter().flat_map(|part| &part.edits) {
            let mut read = || {
                tools::check(packages, &edit.tool, edit.args.keys(), edit.with.keys())?;
                let step = Step {
                    by: PackageId::clone(id),
                    tool: tools::find(tools, packages, &edit.tool)?,
                    request: request(chosen.package, edit)?,
                };
                anyhow::Ok((home::resolve(homes, id, &edit.file)?, step))
            };
            let (dest, step) = read().with_context(|| format!("{id}'s edit of {}", edit.file))?;
            all.entry(dest).or_default().push(step);
        }
    }
    let ordered = |(dest, steps)| (dest, chain::order(packages, steps));
    Ok(all.into_iter().map(ordered).collect())
}

fn request(package: &Package, edit: &Edit) -> Result<Request> {
    let mut request = Request::new();
    if !edit.args.is_empty() {
        request.extend(chain::args(&edit.args)?);
    }
    for (name, path) in &edit.with {
        request.insert(format!("with.{name}"), own_files::one(package, path)?);
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::{self, Collected};
    use crate::manifest::Origin;
    use crate::platform;
    use crate::resolve::Packages;
    use crate::sandbox::tests::wasm;
    use std::path::Path;

    /// What's in `a.txt` with these mods, which can use `join`: it puts the first thing it gets after the file.
    fn edited(dir: &Path, mods: &[&str]) -> Result<Vec<u8>> {
        let join = "(call $copy (i32.const 0) (i64.const 0) (call $size (i32.const 0)))
                    (call $copy (i32.const 1) (i64.const 0) (call $size (i32.const 1)))
                    (drop (call $input (i32.const 8) (i32.const 6)))
                    (drop (call $input (i32.const 14) (i32.const 4)))";
        std::fs::write(dir.join("join.wasm"), wasm("copy size input", join)?)?;
        // One that's big enough to stay a file.
        std::fs::write(dir.join("a.txt"), "a".repeat(2000))?;
        std::fs::write(dir.join("b"), "b")?;
        std::fs::write(dir.join("c"), "c")?;
        let any = "{ '*' = { description = '', example = 1 } }";
        let tool = &format!("tool = 'join.wasm'\nargs = {any}\nwith = {any}");
        let base = "platform.any.files.'a.txt' = 'x/a.txt'";
        let mut packages = Packages::new();
        for (i, text) in [tool.as_str(), base].iter().chain(mods).enumerate() {
            let text = format!(
                "description = ''\nrequires.join = 'git+https://t/r#p0'\nrequires.base = 'git+https://t/r#p1'\n{text}"
            );
            let package = Package {
                origin: Origin::Local(dir.to_owned()),
                lock: Vec::new(),
                manifest: toml::from_str(&text)?,
            };
            packages.insert(format!("git+https://t/r#p{i}").try_into()?, package);
        }
        let choices = Choices::new();
        let chosen = platform::choose(&packages, &choices, None)?;
        let Collected { mut wanted, .. } =
            collect::files(&chosen, &packages, &Homes::default(), &choices)?;
        make(
            &mut wanted,
            &chosen,
            &packages,
            &mut Tools::default(),
            &Homes::default(),
            &choices,
            |_| Ok(None),
        )?;
        let file = wanted.into_values().next().context("no files")?;
        let digest = content::digest(&file.content)?;
        assert_eq!(digest, file.sha256);
        content::into_bytes(file.content)
    }

    fn edit(file: &str, tool: &str, with: &str) -> String {
        format!("[[platform.any.edits]]\nfile = '{file}'\ntool = '{tool}'\nwith.a = '{with}'\n")
    }

    #[test]
    fn edits_files_in_order() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let (b, c) = (edit("x/a.txt", "join", "b"), edit("x/a.txt", "join", "c"));
        let ends = |mods: &[&str]| -> Result<String> {
            let bytes = edited(dir.path(), mods)?;
            assert!(bytes.len() >= 2000);
            Ok(String::from_utf8(bytes)?.trim_start_matches('a').to_owned())
        };
        assert_eq!(ends(&[])?, "");
        assert_eq!(ends(&[&b])?, "b");
        assert_eq!(ends(&[&format!("{c}{b}")])?, "cb");
        assert!(ends(&[&b, &c]).is_err(), "no order between packages");
        let after = format!("requires.p2 = 'git+https://t/r#p2'\n{c}");
        assert_eq!(ends(&[&b, &after])?, "bc", "one on top of the other");
        let own = "platform.any.files.'c' = 'x/a.txt'";
        let theirs = |mods: &[&str]| edited(dir.path(), mods);
        assert_eq!(theirs(&[own])?, b"c", "its own file, not base's");
        let on_own = format!("requires.p2 = 'git+https://t/r#p2'\n{b}");
        assert_eq!(theirs(&[own, &on_own])?, b"cb", "an edit on top of that");
        let values = edit("x/a.txt", "join", "b").replace("with.a = 'b'", "args.k = [1, true]");
        assert_eq!(ends(&[&values])?, r#"{"k":[1,true]}"#);
        let error = ends(&[&b.replace("with.a", "with.b")]).err();
        let error = error.map(|e| format!("{e:#}")).unwrap_or_default();
        assert!(error.contains("no use for with.b"), "{error}");
        let says = "tool = 'join.wasm'\nwith.b = { description = 'more', example = 'b' }";
        let its = |with: &str| format!("requires.says = 'git+https://t/r#p2'\n{}", with);
        let good = its(&edit("x/a.txt", "says", "b").replace("with.a", "with.b"));
        let error = ends(&[says, &its(&edit("x/a.txt", "says", "b"))]).err();
        let error = error.map(|e| format!("{e:#}")).unwrap_or_default();
        assert!(
            error.contains("has no with.a. It takes:\n  with.b: more"),
            "{error}"
        );
        let error = ends(&[says, &good]).err();
        let error = error.map(|e| format!("{e:#}")).unwrap_or_default();
        assert!(
            error.contains("no use for with.b"),
            "what it says is wrong: {error}"
        );
        for (file, tool, with) in [
            ("x/other.txt", "join", "b"),
            ("x/a.txt", "base", "b"),
            ("x/a.txt", "missing", "b"),
            ("x/a.txt", "join", "missing"),
            ("x/a.txt", "join", "."),
        ] {
            assert!(
                ends(&[&edit(file, tool, with)]).is_err(),
                "{file} {tool} {with}"
            );
        }
        Ok(())
    }
}
