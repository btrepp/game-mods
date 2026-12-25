# A mod loader

A loader is a mod that other mods require. If it works with several games, make two kinds of package: the loader, which
knows no games, and a small one for each game, which says where it goes.

If it always goes at the top of the game folder, like BepInEx, you only need the first. If a loader already has a
package, use the same address as other mods. The same loader from two addresses counts as two mods with the same files,
and modset stops.

## The loader

Leave out `game`. For example, [ue4ss](https://github.com/btrepp/game-mods/blob/main/src/mods/ue4ss/modset.toml):

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."
tags = ["loader", "unreal"]
folder = "the one that the game's real program is in, like TheirGame/Binaries/Win64"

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

- Paths only say how its own files go together.
- `folder` says, in words, where all of that has to go. Windows games only load a DLL like this one from the folder that
  their program is in, and in Unreal games that isn't the top one.
- With `[settings.config]`, mods can change its settings file by name.
- The `unreal` tag is the engine. Games have it too, so the catalogue shows which loaders go with which games.

## The loader in a game

This one requires both, and puts one [in the other](../format/keys.md#putting-a-package-in-a-folder):

```toml
description = "UE4SS, the Lua mod loader, for MechWarrior 5: Clans, without the hooks that crash it."
tags = ["loader"]
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-clans"

[requires]
ue4ss = { mod = "git+https://github.com/btrepp/game-mods#src/mods/ue4ss", in = "MW5Clans/Binaries/Win64" }
```

It's also the place for settings that the game needs from the loader. Mods for the game then require this one, and
get the loader in the right place.
