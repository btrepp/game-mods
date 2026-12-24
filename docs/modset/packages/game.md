# A game

Mods for the same game share one package that describes it. Check the
[catalogue](../catalogue/README.md) and other mods for the game before you make one.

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
- `exe-dir` is the folder its program is in. Mods use it as `%EXE_DIR%`. Leave it out if no mod needs it.
- `[settings.<file>]` names a settings file, so that mods can change it.

Commit it to a git repo, for example as `their-game/modset.toml`. Mods then use its address:

```toml
game = "git+https://github.com/someone/song-mods#their-game"
```

Players don't add games. They come with the mods.
