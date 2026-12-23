//! Finds installed Steam games, using Steam's own files.

use crate::app_id::AppId;
use crate::dirs;
use crate::recipe::Package;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    pub build: u32,
}

/// Every game Steam has installed.
pub fn installed(steam: Option<&Path>) -> Result<BTreeMap<AppId, Game>> {
    let roots = match steam {
        Some(dir) => vec![dir.to_owned()],
        None => usual_places()?,
    };
    // Last one wins in the map, so go backwards to prefer the first place.
    let libraries = roots.iter().rev().flat_map(|root| libraries(root));
    Ok(libraries
        .flat_map(|library| games_in(&library.join("steamapps")))
        .collect())
}

/// Skips manifests that don't parse or whose folder is gone, like half-removed games.
fn games_in(steamapps: &Path) -> Vec<(AppId, Game)> {
    let Ok(entries) = std::fs::read_dir(steamapps) else {
        return Vec::new();
    };
    let paths = entries.flatten().map(|entry| entry.path());
    let manifests = paths.filter(|path| path.extension().is_some_and(|e| e == "acf"));
    manifests
        .filter_map(|path| game(steamapps, &std::fs::read_to_string(path).ok()?).ok())
        .collect()
}

fn game(steamapps: &Path, acf: &str) -> Result<(AppId, Game)> {
    let get = |key| {
        values(acf, key)
            .next()
            .with_context(|| format!("no {key} in Steam's manifest"))
    };
    let folder = RelPath::try_from(get("installdir")?)?;
    let dir = steamapps.join("common").join(folder.as_str());
    if !dir.is_dir() {
        bail!("{} is missing", dir.display());
    }
    let build = get("buildid")?.parse().context("buildid")?;
    let name = get("name")?;
    Ok((get("appid")?.try_into()?, Game { name, dir, build }))
}

fn usual_places() -> Result<Vec<PathBuf>> {
    let home = dirs::home()?;
    let linux = [
        ".local/share/Steam",
        ".steam/steam",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ];
    let windows = std::env::var_os("ProgramFiles(x86)").map(|dir| PathBuf::from(dir).join("Steam"));
    Ok(linux
        .iter()
        .map(|dir| home.join(dir))
        .chain(windows)
        .collect())
}

fn libraries(steam: &Path) -> Vec<PathBuf> {
    let listed =
        std::fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    std::iter::once(steam.to_owned())
        .chain(values(&listed, "path").map(PathBuf::from))
        .collect()
}

/// Every value of `key` in one of Steam's `"key"  "value"` files.
fn values(text: &str, key: &str) -> impl Iterator<Item = String> {
    text.lines().filter_map(move |line| {
        let (name, rest) = line.trim().strip_prefix('"')?.split_once('"')?;
        let value = rest.trim().strip_prefix('"')?.strip_suffix('"')?;
        (name == key).then(|| value.replace("\\\\", "\\"))
    })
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
        if let Some(tested) = recipe.tested_build.filter(|tested| *tested != game.build) {
            say!(
                "  warning: {id} was tested on build {tested}; this is {}",
                game.build
            );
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
