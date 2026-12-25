# A mod loader

A loader is a mod that other mods require. If it works with several games:

- leave out `game`
- use `%EXE_DIR%` for files that go next to the game's program. Each game's package says where that is

For example, [ue4ss](https://github.com/btrepp/game-mods/blob/main/src/mods/ue4ss/modset.toml):

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."
tags = ["loader", "unreal"]

[requires]
ini = "github:btrepp/game-mods#ini"

[platform.windows-x64]
source.url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip"
source.sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45"
files."dwmapi.dll" = "%EXE_DIR%/dwmapi.dll"
files."ue4ss/UE4SS.dll" = "%EXE_DIR%/ue4ss/UE4SS.dll"
files."ue4ss/UE4SS-settings.ini" = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
files."ue4ss/LICENSE" = "%EXE_DIR%/ue4ss/LICENSE"

[settings.config]
path = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
tool = "ini"
```

The `unreal` tag is the engine. Games have it too, so the catalogue shows which loaders go with which games.

With `[settings.config]`, mods can change its settings file by name.

If a loader already has a package, use the same address as other mods. The same loader from two addresses
counts as two mods with the same files, and modset stops.
