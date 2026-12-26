# A mod for any game

Some mods aren't for one game, like loaders and mods for an engine. They leave out `game`, and say what folder they need.
For example,
[ue4ss](https://github.com/btrepp/game-mods/blob/main/dist/mods/ue4ss/modset.toml):

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."
tags = ["unreal"]

[in]
description = "the folder with the game's program"
example = "TheirGame/Binaries/Win64"

[requires]
ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

[platform.windows-x64]
source.url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip"
source.sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45"
files."dwmapi.dll" = "dwmapi.dll"
files."ue4ss/UE4SS.dll" = "ue4ss/UE4SS.dll"
files."ue4ss/UE4SS-settings.ini" = "ue4ss/UE4SS-settings.ini"
files."ue4ss/LICENSE" = "ue4ss/LICENSE"

[settings.config]
path = "ue4ss/UE4SS-settings.ini"
tool = "ini"
```

- `[in]` says which folder it needs, for whoever requires it.
- With `[settings.config]`, mods can change its settings file by name.
- The `unreal` tag is the engine. The catalogue uses it to match mods and games.

If there's a package for it already, use that. Two for the same mod have the same files, and modset stops.

## Shipping a loader

Make two packages: the loader, as above, and a small mod for each game that
[puts it in the right folder](../format/keys.md#putting-a-package-in-a-folder), with any settings the game needs. Other
mods for the game require that one:

```toml
description = "UE4SS for MechWarrior 5: Clans."
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-clans"

[requires.ue4ss]
mod = "git+https://github.com/btrepp/game-mods#dist/mods/ue4ss"
in = "MW5Clans/Binaries/Win64"
```
