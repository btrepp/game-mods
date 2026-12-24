# A game

A game's package only describes the game:

```toml
description = "MechWarrior 5: Clans"

[game]
steam = 2000890
exe-dir = "MW5Clans/Binaries/Win64"

[settings.engine]
path = "%LOCALAPPDATA%/MW5Clans/Saved/Config/Windows/Engine.ini"
format = "ini"
```

- `steam` is the number in the address of its Steam store page.
- `exe-dir` is the folder its program is in, which `%EXE_DIR%` stands for. Leave it out if that's the
  top of the game folder and no mod uses `%EXE_DIR%`.
- `[settings.<file>]` is for each of its settings files that mods may want to set something in, with a
  name for each.

It's a package so that this is in one place, and not in every mod for the game. It's also how modset
knows that two mods are for the same game: they name the same package. So before you make one, look
for one in the [catalogue](../catalogue/README.md) or in other mods for that game.

If there isn't one, commit it to your mod's repo, for example as `their-game/modset.toml`. Mods then
have `game = "git+https://github.com/someone/song-mods#their-game"`. Nobody adds a game to a set. It comes with the
mods.
