//! Finds installed Steam games, using Steam's own files.

use crate::app_id::AppId;
use crate::dirs;
use crate::game::{Game, InSteam};
use crate::rel_path::RelPath;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every game Steam has installed.
pub fn installed(steam: Option<&Path>) -> Result<BTreeMap<AppId, Game>> {
    let roots = match steam {
        Some(dir) => vec![dir.to_owned()],
        None => usual_places()?,
    };
    // Last one wins in the map, so go backwards to prefer the first place.
    let games = roots.iter().rev().flat_map(|root| {
        let libraries = libraries(root).into_iter();
        libraries.flat_map(move |library| games_in(root, &library.join("steamapps")))
    });
    Ok(games.collect())
}

/// Skips manifests that don't parse or whose folder is gone, like half-removed games.
fn games_in(root: &Path, steamapps: &Path) -> Vec<(AppId, Game)> {
    let Ok(entries) = std::fs::read_dir(steamapps) else {
        return Vec::new();
    };
    let paths = entries.flatten().map(|entry| entry.path());
    let manifests = paths.filter(|path| path.extension().is_some_and(|e| e == "acf"));
    manifests
        .filter_map(|path| game(root, steamapps, &std::fs::read_to_string(path).ok()?).ok())
        .collect()
}

fn game(root: &Path, steamapps: &Path, acf: &str) -> Result<(AppId, Game)> {
    let get = |key| {
        values(acf, key)
            .next()
            .with_context(|| format!("no {key} in Steam's manifest"))
    };
    let folder = RelPath::try_from(get("installdir")?)?;
    let dir = steamapps.join("common").join(folder.as_str());
    let dir = dirs::full(&dir).with_context(|| format!("{} is missing", dir.display()))?;
    let build = get("buildid")?.parse().context("buildid")?;
    let app = AppId(get("appid")?.parse().context("appid")?);
    let name = get("name")?;
    Ok((
        app,
        Game {
            name,
            dir,
            local_app_data: local_app_data(steamapps, app),
            steam: Some(InSteam {
                app,
                build,
                root: root.to_owned(),
            }),
        },
    ))
}

/// Windows' own, or the one in the game's Proton prefix, which is in the game's library.
fn local_app_data(steamapps: &Path, app: AppId) -> Option<PathBuf> {
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    }
    let prefix = steamapps
        .join("compatdata")
        .join(app.0.to_string())
        .join("pfx");
    Some(prefix.join("drive_c/users/steamuser/AppData/Local"))
}

fn usual_places() -> Result<Vec<PathBuf>> {
    let home = dirs::home()?;
    let in_home = [
        ".local/share/Steam",
        ".steam/steam",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        "Library/Application Support/Steam", // macOS
    ];
    let windows = std::env::var_os("ProgramFiles(x86)").map(|dir| PathBuf::from(dir).join("Steam"));
    Ok(in_home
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
