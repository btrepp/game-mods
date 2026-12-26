# A mod of your own

Say you've made a BepInEx plugin for STAGE TOUR, `SongTimer.dll`. Put it in a folder with a
`modset.toml`:

```
song-timer/
  modset.toml
  SongTimer.dll
```

```toml
description = "Shows how long is left in a song."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires] # a name to use in this file = where it is
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour-bepinex"
ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

[platform.any]
# path in the package = path in the game folder
files."SongTimer.dll" = "BepInEx/plugins/song-timer/SongTimer.dll"

[settings.config] # a settings file, by any name
path = "BepInEx/config/song-timer.cfg"
tool = "ini" # what changes it, from [requires]

[values.self.config.Display] # values in that
Corner = "top-left"
```

- `game` is the address of the game's `game.toml`. Look in the [catalogue](https://btrepp.github.io/game-mods/catalogue/), or
  [make one](game.md).
- `[requires]` is what your mod needs, like its loader, and [tools](tool.md) for its files.
- [`modset lock`](publish.md#lock-its-versions) writes down the versions of those, before you publish.
- `[platform.any]` has the files for every build of the game. If builds also need their own files, see
  [A mod with several builds](several-builds.md).
- `files` lists what to install. A folder brings everything in it. For a file, give the full new name.
- `[settings.<file>]` is a settings file that players or other mods can change. Optional.
- `[values]` is for settings the mod needs to work. Optional.

A mod that only changes settings doesn't need a `[platform.any]`, like
[mw5-clans-console-mode](https://github.com/btrepp/game-mods/blob/main/src/mods/mw5-clans-console-mode/modset.toml).
