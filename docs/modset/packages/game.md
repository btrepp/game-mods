# A game

A `game.toml` describes a game, so that mods for it don't have to. Look in the
[catalogue](https://btrepp.github.io/game-mods/catalogue/) first, as mods for a game work together best when
they all use the same one.

If there isn't one yet:

```toml
# game.toml
description = "MechWarrior 5: Clans"
tags = ["unreal"]
steam = 2000890
exe-dir = "MW5Clans/Binaries/Win64"

[requires]
ini = "github:btrepp/game-mods#ini"

[settings.engine]
path = "%LOCALAPPDATA%/MW5Clans/Saved/Config/Windows/Engine.ini"
tool = "ini"
```

- `tags` has its engine, with the same word as the [loaders](loader.md) for it.
- `steam` is the number in the address of its Steam store page.
- `exe-dir` is the folder its program is in. Mods use it as `%EXE_DIR%`. Leave it out if no mod needs it.
- `[settings.<file>]` names a settings file, so that mods can change it. Its [tool](tool.md) is in `[requires]`.

Give it a folder of its own and [publish it](publish.md) like any other package, so that others can use it
too. Mods then have its address:

```toml
game = "git+https://github.com/someone/song-mods#their-game"
```

What mods get from it is the game's folder: their paths start there, and `%EXE_DIR%` is the only other one in it.
modset finds it through Steam, so nobody writes down where it is.

## Anti-cheat

If the game has any, say what it's called:

```toml
anti-cheat = "VAC"
```

modset then warns players who bring mods. If you leave it out, it looks for Easy Anti-Cheat and BattlEye in the game's
folder, but others, like VAC, leave nothing there to find.

If there's a way to keep a modded game out of multiplayer, make that a mod, and put it in the game's `[requires]`.
[offline](https://github.com/btrepp/game-mods/tree/main/src/mods/offline) is a simple one for any game, on Linux.
Everyone who mods the game then has it, unless they [turn it off](../overrides/off.md).

## While you're trying things out

You can also put the `game.toml` next to your mod's `modset.toml`, which then has:

```toml
game = "./game.toml"
```

That saves publishing two packages. Other mods can use your mod's address as their `game`, and only get the
game.
