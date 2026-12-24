//! What Proton has to be told about the mods' DLLs. Windows uses a DLL next to the game's program
//! before its own one with that name, but Proton only does if the launch option says so.

use crate::dest::{Dest, Root};
use crate::package_id::is_part;
use crate::platform::Platform;
use crate::rel_path::{RelPath, fold};
use std::collections::BTreeSet;

/// The environment for the launch option, if any of these files needs it.
pub fn overrides<'a>(
    files: impl Iterator<Item = &'a Dest>,
    exe_dir: Option<&RelPath>,
    game: Option<Platform>,
) -> Option<String> {
    if !cfg!(target_os = "linux") || !may_be_windows(game) {
        return None;
    }
    let names: BTreeSet<String> = files.filter_map(|file| dll(file, exe_dir)).collect();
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

/// Its name without `.dll`, if it's next to the game's program. None of Windows' own have a name
/// that isn't safe in a launch option.
fn dll(file: &Dest, exe_dir: Option<&RelPath>) -> Option<String> {
    let path = file.path.as_str();
    let (dir, name) = path.rsplit_once('/').unwrap_or((".", path));
    let beside = file.root == Root::Game && fold(dir) == fold(exe_dir.map_or(".", RelPath::as_str));
    let name = name.to_lowercase();
    let name = name.strip_suffix(".dll").filter(|name| is_part(name))?;
    beside.then(|| name.to_owned())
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
        let dir = RelPath::try_from("Game/Win64".to_owned())?;
        let of = |dir, game| overrides(files.iter(), dir, game);
        let both = Some(r#"WINEDLLOVERRIDES="dwmapi,xinput1_3=n,b""#.to_owned());
        assert_eq!(of(Some(&dir), Some(Platform::WindowsX64)), both);
        assert_eq!(of(Some(&dir), None), both, "can't tell");
        assert_eq!(of(Some(&dir), Some(Platform::LinuxX64)), None);
        let top = Some(r#"WINEDLLOVERRIDES="top=n,b""#.to_owned());
        assert_eq!(of(None, Some(Platform::WindowsX64)), top);
        Ok(())
    }
}
