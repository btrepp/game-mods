//! What Proton has to be told about the mods' DLLs. Windows uses a DLL next to the game's program
//! before its own one with that name, but Proton only does if the launch option says so.

use crate::dest::{Dest, Root};
use crate::detect;
use crate::game_dir;
use crate::package_id::is_part;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::tree;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The environment for the launch option, if any of these files needs it.
pub fn overrides<'a>(
    files: impl Iterator<Item = &'a Dest>,
    dir: &Path,
    game: Option<Platform>,
) -> Option<String> {
    if !cfg!(target_os = "linux") || !may_be_windows(game) {
        return None;
    }
    let names: BTreeSet<String> = files.filter_map(|file| dll(file, dir)).collect();
    let names: Vec<String> = names.into_iter().collect();
    (!names.is_empty()).then(|| format!("WINEDLLOVERRIDES=\"{}=n,b\"", names.join(",")))
}

fn may_be_windows(game: Option<Platform>) -> bool {
    match game {
        None
        | Some(
            Platform::Any | Platform::WindowsArm64 | Platform::WindowsX64 | Platform::WindowsX86,
        ) => true,
        Some(
            Platform::LinuxArm64
            | Platform::LinuxX64
            | Platform::LinuxX86
            | Platform::MacArm64
            | Platform::MacX64,
        ) => false,
    }
}

/// Its name without `.dll`, if it's next to a program of the game's. None of Windows' own have a name
/// that isn't safe in a launch option.
fn dll(file: &Dest, dir: &Path) -> Option<String> {
    let path = file.path.as_str();
    let (folder, name) = path.rsplit_once('/').unwrap_or((".", path));
    let name = name.to_lowercase();
    let name = name.strip_suffix(".dll").filter(|name| is_part(name))?;
    let folder = RelPath::try_from(folder.to_owned()).ok()?;
    let beside = || detect::has_windows_program(&folder_in(dir, &folder));
    (file.root == Root::Game && beside()).then(|| name.to_owned())
}

/// Whatever letter case it has there.
fn folder_in(dir: &Path, folder: &RelPath) -> PathBuf {
    if *folder == RelPath::folder() {
        return dir.to_owned();
    }
    tree::find(&game_dir::plain(dir), folder).own
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn only_dlls_next_to_a_windows_program() -> Result<()> {
        let files = [
            "Game/Win64/xinput1_3.dll",
            "game/win64/DWMAPI.dll",
            "Game/Win64/ue4ss/UE4SS.dll",
            "Game/Win64/readme.txt",
            "%LOCALAPPDATA%/Game/Win64/other.dll",
            "top.dll",
        ]
        .into_iter()
        .map(|file| Dest::try_from(file.to_owned()))
        .collect::<Result<Vec<_>>>()?;
        let game = tempfile::tempdir()?;
        let of = |platform| overrides(files.iter(), game.path(), platform);
        assert_eq!(of(None), None, "no programs");
        std::fs::create_dir_all(game.path().join("Game/Win64/ue4ss"))?;
        std::fs::write(game.path().join("Game/Win64/Game.EXE"), "")?;
        let beside = Some(r#"WINEDLLOVERRIDES="dwmapi,xinput1_3=n,b""#.to_owned());
        assert_eq!(of(Some(Platform::WindowsX64)), beside);
        assert_eq!(of(None), beside, "can't tell");
        assert_eq!(of(Some(Platform::LinuxX64)), None);
        std::fs::write(game.path().join("start.exe"), "")?;
        let both = Some(r#"WINEDLLOVERRIDES="dwmapi,top,xinput1_3=n,b""#.to_owned());
        assert_eq!(of(None), both);
        Ok(())
    }
}
