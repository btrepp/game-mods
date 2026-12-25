//! Values that packages set in settings files. What the values mean is up to the tool for that file.

use crate::chain::{self, Step};
use crate::collect::{Kind, Wanted, WantedFiles};
use crate::content::{self, Content};
use crate::dest::{self, Dest};
use crate::digest;
use crate::manifest::{Manifest, game_facts};
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use crate::tools::{self, Tools};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// A file that a package keeps its settings in.
#[derive(Clone, Debug)]
pub struct SettingsFile {
    pub path: RelPath,
    /// The package that sets values in it.
    pub tool: PackageId,
}

/// By the file's name, what to set in it.
pub type Asked = BTreeMap<String, serde_json::Value>;

/// Everything to set, by file, in the order to do it.
pub type Settings = BTreeMap<Dest, Vec<Step>>;

/// Every package's values, in the files it keeps them in.
pub fn collect(
    packages: &Packages,
    tools: &mut Tools,
    exe_dir: Option<&RelPath>,
) -> Result<Settings> {
    let mut all = Settings::new();
    for (id, package) in packages {
        for (by, name, values) in asked(id, &package.manifest, packages) {
            let SettingsFile { path, tool } = file(id, &package.manifest, name)?;
            let dest = dest::resolve(path, exe_dir).with_context(|| format!("package {id}"))?;
            let names = values.as_object().into_iter().flat_map(|all| all.keys());
            tools::check(packages, tool, names, [])
                .with_context(|| format!("{by}'s values for {dest}"))?;
            let tool = tools::find(tools, packages, tool)?;
            if !tool.editor.can_undo() {
                bail!("{} can't undo, so it can't be for settings", tool.name);
            }
            let step = Step {
                by: by.clone(),
                tool,
                request: chain::args(values)?,
            };
            all.entry(dest).or_default().push(step);
        }
    }
    let ordered = |(dest, steps)| (dest, chain::order(packages, steps));
    Ok(all.into_iter().map(ordered).collect())
}

fn file<'a>(id: &PackageId, manifest: &'a Manifest, name: &str) -> Result<&'a SettingsFile> {
    let files = &manifest.settings;
    files.get(name).with_context(|| {
        let has: Vec<&str> = files.keys().map(String::as_str).collect();
        match has.as_slice() {
            [] => format!("{id} has no settings files, so there's no {name:?} to set values in"),
            _ => format!(
                "{id} has no settings file called {name:?}, only {}",
                has.join(", ")
            ),
        }
    })
}

/// Who asks for what in which of a package's files, itself included. A set has one game, so what mods
/// say about theirs is about that one, whatever address they have for it.
fn asked<'a>(
    id: &'a PackageId,
    manifest: &'a Manifest,
    packages: &'a Packages,
) -> Vec<(&'a PackageId, &'a str, &'a serde_json::Value)> {
    let is_game = game_facts(manifest).is_some();
    let others = packages.iter().filter_map(|(by, other)| {
        let asks = if is_game {
            Some(&other.manifest.game_values)
        } else {
            other.manifest.requires.get(id)
        };
        Some((by, asks?))
    });
    std::iter::once((id, &manifest.values))
        .chain(others)
        .flat_map(|(by, asks)| asks.iter().map(move |(name, v)| (by, name.as_str(), v)))
        .collect()
}

/// Makes the settings in the files about to be installed, adding files that no package has.
pub fn overlay(packages: &Packages, settings: &Settings, wanted: &mut WantedFiles) -> Result<()> {
    for (path, steps) in settings {
        let entry = wanted.entry(path.clone()).or_insert_with(|| Wanted {
            over: None,
            kind: Kind::Default,
            executable: false,
            sha256: digest::of(&[]),
            content: Content::Here(Vec::new()),
        });
        let set = || {
            let made = chain::run(steps, &entry.content)?.0;
            chain::check(packages, steps, &made)?;
            anyhow::Ok((content::digest(&made)?, made))
        };
        (entry.sha256, entry.content) = set().with_context(|| format!("settings for {path}"))?;
    }
    Ok(())
}

/// Marks the settings files that packages ship, as players may edit those.
pub fn mark(
    packages: &Packages,
    exe_dir: Option<&RelPath>,
    wanted: &mut WantedFiles,
) -> Result<()> {
    for (id, package) in packages {
        for file in package.manifest.settings.values() {
            let dest =
                dest::resolve(&file.path, exe_dir).with_context(|| format!("package {id}"))?;
            if let Some(file) = wanted.get_mut(&dest).filter(|f| f.kind == Kind::Shipped) {
                file.kind = Kind::ShippedSettings;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{File, tests::alone};
    use crate::manifest::{Origin, Package};

    /// Who asks for what, by the package whose file it is.
    fn asks(texts: &[(File, &str)]) -> Result<Vec<String>> {
        let mut packages = Packages::new();
        for (i, (file, text)) in texts.iter().enumerate() {
            let package = Package {
                origin: Origin::Local("".into()),
                manifest: alone(*file, &format!("description = ''\n{text}"))?,
            };
            packages.insert(format!("github:t/p{i}").try_into()?, package);
        }
        let mut all = Vec::new();
        for (id, package) in &packages {
            for (by, name, values) in asked(id, &package.manifest, &packages) {
                file(id, &package.manifest, name)?;
                all.push(format!("{by} {name} {values}").replace("github:t/", ""));
            }
        }
        Ok(all)
    }

    const TOOL: &str = "requires.t = 'github:t/tool'";

    #[test]
    fn passes_on_what_everyone_asks() -> Result<()> {
        let loader = format!(
            "{TOOL}\nsettings.f = {{ path = 'a.cfg', tool = 't' }}\nvalues.self.f.S.k = 1.0"
        );
        let loader = (File::Mod, loader.as_str());
        let user = "requires.x = 'github:t/p0'\nvalues.x.f = { S.k = 2, top = ['a', true] }";
        assert_eq!(
            asks(&[loader, (File::Mod, user)])?,
            [
                r#"p0 f {"S":{"k":1.0}}"#,
                r#"p1 f {"S":{"k":2},"top":["a",true]}"#
            ]
        );
        let wrong = "requires.x = 'github:t/p0'\nvalues.x.g.k = 1";
        assert!(asks(&[loader, (File::Mod, wrong)]).is_err(), "no such file");
        Ok(())
    }

    #[test]
    fn mods_set_the_games_values() -> Result<()> {
        let game = format!("steam = 1\n{TOOL}\nsettings.engine = {{ path = 'e.ini', tool = 't' }}");
        // Whatever address it has for the game.
        let user = "game = 'github:t/other'\nvalues.game.engine.S.k = 1";
        assert_eq!(
            asks(&[(File::Game, &game), (File::Mod, user)])?,
            [r#"p1 engine {"S":{"k":1}}"#]
        );
        Ok(())
    }
}
