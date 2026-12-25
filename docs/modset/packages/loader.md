# A mod loader

A loader for several games leaves out `game`. For example,
[ue4ss](https://github.com/btrepp/game-mods/blob/main/src/mods/ue4ss/modset.toml):

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."
tags = ["loader", "unreal"]

[in]
description = "the folder with the game's program"
example = "TheirGame/Binaries/Win64"

[requires]
ini = "github:btrepp/game-mods#ini"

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

- `[in]` says which folder it needs. Leave it out if that's always the top of the game folder, like for BepInEx.
- With `[settings.config]`, mods can change its settings file by name.
- The `unreal` tag is the engine. The catalogue uses it to match loaders and games.

If a loader already has a package, use that. Two for the same loader have the same files, and modset stops.

## In a game

A small mod for each game [puts it in the right folder](../format/keys.md#putting-a-package-in-a-folder), with any settings
the game needs. Other mods for the game require this one:

```toml
description = "UE4SS for MechWarrior 5: Clans."
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-clans"

[requires.ue4ss]
mod = "git+https://github.com/btrepp/game-mods#src/mods/ue4ss"
in = "MW5Clans/Binaries/Win64"
```
