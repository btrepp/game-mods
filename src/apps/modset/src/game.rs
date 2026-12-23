//! A game's folder, and whether packages can go in it.

use crate::recipe::Package;
use crate::resolve::Packages;
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    /// Steam's build number, if it came from Steam.
    pub steam_build: Option<u32>,
}

/// Stops if a package can't work here; only warns about an untested build.
pub fn check(game: &Game, packages: &Packages) -> Result<()> {
    for Package { id, recipe, .. } in packages.values() {
        if let Some(missing) = recipe
            .needs
            .iter()
            .find(|path| !game.dir.join(path.as_str()).exists())
        {
            bail!("{id} needs {missing}, which this build of the game doesn't have");
        }
        if let (Some(tested), Some(build)) = (recipe.tested_steam_build, game.steam_build)
            && tested != build
        {
            say!("  warning: {id} was tested on Steam build {tested}; this is {build}");
        }
    }
    Ok(())
}

/// Whether a program from the game folder is running (Linux; Windows locks the files).
pub fn is_running(dir: &Path) -> bool {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    processes
        .flatten()
        .any(|p| std::fs::read_link(p.path().join("exe")).is_ok_and(|exe| exe.starts_with(dir)))
}
