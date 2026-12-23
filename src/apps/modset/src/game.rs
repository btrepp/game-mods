//! Finds an installed Steam game from its app ID, using Steam's own files.

use crate::dirs;
use crate::recipe::Package;
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

pub struct Game {
    pub name: String,
    pub dir: PathBuf,
    pub build: u32,
}

pub fn find(steam: Option<&Path>, app_id: u32) -> Result<Game> {
    let roots = match steam {
        Some(dir) => vec![dir.to_owned()],
        None => usual_places()?,
    };
    let libraries = roots.iter().flat_map(|root| libraries(root));
    for library in libraries {
        let steamapps = library.join("steamapps");
        if let Ok(acf) =
            std::fs::read_to_string(steamapps.join(format!("appmanifest_{app_id}.acf")))
        {
            return installed(&steamapps, &acf);
        }
    }
    bail!("not installed in any Steam library")
}

fn installed(steamapps: &Path, acf: &str) -> Result<Game> {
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
    Ok(Game {
        name: get("name")?,
        dir,
        build: get("buildid")?.parse().context("buildid")?,
    })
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
pub fn check(game: &Game, app_id: u32, packages: &[Package]) -> Result<()> {
    for Package { id, recipe, .. } in packages {
        if let Some(other) = recipe.app_id.filter(|other| *other != app_id) {
            bail!("{id} is for Steam app {other}");
        }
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
