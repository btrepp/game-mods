//! Changes to files that are about to be installed, whichever package they're from. Tools make them, which
//! are packages too.

use crate::choice::Choices;
use crate::collect::{Wanted, WantedFiles};
use crate::content;
use crate::dest::{self, Dest};
use crate::dirs;
use crate::manifest::{Edit, Package};
use crate::own_files;
use crate::package_id::PackageId;
use crate::platform::AllChosen;
use crate::rel_path::RelPath;
use crate::tool::{self, Tool};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::Path;

/// Those that were needed so far.
type Tools<'a> = BTreeMap<&'a PackageId, Tool>;

pub fn make(
    all: &mut WantedFiles,
    packages: &AllChosen,
    exe_dir: Option<&RelPath>,
    choices: &Choices,
) -> Result<()> {
    let mut by: BTreeMap<Dest, &PackageId> = BTreeMap::new();
    let mut tools = Tools::new();
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            continue;
        }
        for edit in chosen.parts.iter().flat_map(|part| &part.edits) {
            let dest =
                dest::resolve(&edit.file, exe_dir).with_context(|| format!("package {id}"))?;
            // One package's are in the order it has them. Between packages there's no order.
            if let Some(other) = by.insert(dest.clone(), id).filter(|other| other != id) {
                bail!("{other} and {id} both edit {dest}");
            }
            let mut edited = || {
                let file = all.get_mut(&dest).context(
                    "no package installs that file, and modset doesn't edit the game's own",
                )?;
                let tool = find(&mut tools, packages, &edit.tool)?;
                run(tool, chosen.package, edit, file, &dirs::temporary()?)
            };
            edited().with_context(|| format!("{id}'s edit of {dest}, with {}", edit.tool))?;
        }
    }
    Ok(())
}

fn find<'a, 'b>(
    tools: &'b mut Tools<'a>,
    packages: &AllChosen<'a>,
    id: &PackageId,
) -> Result<&'b Tool> {
    let (id, chosen) = packages.get_key_value(id).context("the tool isn't there")?;
    if !tools.contains_key(id) {
        let program = chosen.package.manifest.tool.as_ref();
        let program = program.context("that package isn't a tool: it has no tool = \"…\"")?;
        let program = content::into_bytes(own_files::one(chosen.package, program)?)?;
        tools.insert(id, tool::load(&program)?);
    }
    tools.get(id).context("the tool isn't there")
}

fn run(tool: &Tool, by: &Package, edit: &Edit, file: &mut Wanted, temporary: &Path) -> Result<()> {
    let with = own_files::one(by, &edit.with)?;
    let inputs = vec![
        content::open(&file.content, temporary)?,
        content::open(&with, temporary)?,
    ];
    let made = tool::edit(tool, inputs, tempfile::tempfile_in(temporary)?)?;
    let made = content::of_temporary(made)?;
    file.sha256 = content::digest(&made)?;
    file.content = made;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::{self, Collected};
    use crate::manifest::Origin;
    use crate::platform;
    use crate::resolve::Packages;
    use crate::tool::tests::wasm;

    /// What's in `a.txt` with these mods, which can use `join`: it puts `with` after the file.
    fn edited(dir: &Path, mods: &[&str]) -> Result<Vec<u8>> {
        let join = "(call $copy (i32.const 0) (i64.const 0) (call $size (i32.const 0)))
                    (call $copy (i32.const 1) (i64.const 0) (call $size (i32.const 1)))";
        std::fs::write(dir.join("join.wasm"), wasm("copy size", join)?)?;
        // One that's big enough to stay a file.
        std::fs::write(dir.join("a.txt"), "a".repeat(2000))?;
        std::fs::write(dir.join("b"), "b")?;
        std::fs::write(dir.join("c"), "c")?;
        let tool = "tool = 'join.wasm'";
        let base = "platform.any.files.'a.txt' = 'x/a.txt'";
        let mut packages = Packages::new();
        for (i, text) in [tool, base].iter().chain(mods).enumerate() {
            let text = format!(
                "description = ''\nrequires = {{ join = 'github:t/p0', base = 'github:t/p1' }}\n{text}"
            );
            let package = Package {
                origin: Origin::Local(dir.to_owned()),
                manifest: toml::from_str(&text)?,
            };
            packages.insert(format!("github:t/p{i}").try_into()?, package);
        }
        let choices = Choices::new();
        let chosen = platform::choose(&packages, &choices, None)?;
        let Collected { wanted, .. } = collect::files(&chosen, None, &choices)?;
        let file = wanted.into_values().next().context("no files")?;
        let digest = content::digest(&file.content)?;
        assert_eq!(digest, file.sha256);
        content::into_bytes(file.content)
    }

    fn edit(file: &str, tool: &str, with: &str) -> String {
        format!("[[platform.any.edits]]\nfile = '{file}'\ntool = '{tool}'\nwith = '{with}'\n")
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
