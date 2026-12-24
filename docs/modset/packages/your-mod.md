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
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires] # a name to use in this file = where it is
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[platform.any]
# path in the package = path in the game folder
files."SongTimer.dll" = "BepInEx/plugins/song-timer/SongTimer.dll"

[settings.config] # a settings file, by any name
path = "BepInEx/config/song-timer.cfg"
format = "ini"

[values.self.config.Display] # values in that
Corner = "top-left"

[values.bepinex.config.Logging] # and in the loader's
UnityLogListening = false
```

- `game` is the address of a package that describes the game. The [catalogue](../catalogue/README.md) has
  some, and you can [make one](game.md).
- `[requires]` is what your mod needs to work, like its loader. The
  [catalogue](../catalogue/README.md) has some loaders.
- `[platform.any]` says that it works with every build of the game. Every mod has to say which builds
  it's for. Use `any` for scripts, settings, textures, most .NET mods and anything else that isn't
  tied to a build.
- `files` is only what's listed. A folder brings everything in it. Give a file its full new name, not
  only the folder.
- `[settings.<file>]` is for a file that players or other mods may want to set something in.
- `[values]` is only for what the mod can't work without. Leave the rest to the player.
- Leave out either if there's nothing.

A mod that only changes settings has no `files`, but still needs the empty `[platform.any]`. See
[mw5-clans-console-mode](https://github.com/btrepp/game-mods/blob/main/src/mods/mw5-clans-console-mode/modset.toml).
