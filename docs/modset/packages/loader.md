# A mod loader

A loader is a mod like any other, that other mods require. Two things tend to be different:

- If it works with several games, it has no `game`. The mods that require it say which.
- If the loader goes next to the game's program instead of at the top of its folder, use
  `%EXE_DIR%`. The game's package says where that is, so one loader works for all of them.

[ue4ss](https://github.com/btrepp/game-mods/blob/main/src/mods/ue4ss/modset.toml) does both:

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."

[platform.windows-x64]
source.url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip"
source.sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45"
files."dwmapi.dll" = "%EXE_DIR%/dwmapi.dll"
files."ue4ss/UE4SS.dll" = "%EXE_DIR%/ue4ss/UE4SS.dll"
files."ue4ss/UE4SS-settings.ini" = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
files."ue4ss/LICENSE" = "%EXE_DIR%/ue4ss/LICENSE"

[settings.config]
path = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
format = "ini"
```

`[settings.config]` lets mods set values in its settings file by name, without knowing where it is.

A game gets one copy of each package, shared by the mods that require it. That goes by address, so
use the address other mods use for a loader if there is one. Two addresses are two packages, and
modset stops if both install the same file.
