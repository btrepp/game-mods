# A modpack

A modpack is a mod like any other. It just lists other mods, and maybe some settings, instead of having
files of its own. Your [sets](../sets/README.md) are already that, in a folder on your computer. This one
could be either:

```toml
description = "Clans with a controller: gyro aim and the game's own actions in Steam."
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-clans"

[requires]
input = "git+https://github.com/btrepp/game-mods#dist/mods/mw5-clans-steam-input"
console = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans-console-mode"

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

## Send it to a friend

Send them the set's `.toml`. They put it [with their sets](../sets/README.md#where-sets-are) and apply it:

```
modset apply clans
```

They get the newest version of each mod. To give them the same versions as yours, send the `.lock` too.
If it has [files you changed](../sets/your-changes.md), send its `-files` folder as well.

## Share it with everyone

[Publish it](publish.md) like any other package, with its [lock](publish.md#lock-its-versions), so that everyone gets the
versions you tried. People add it to a set of their own, so they can change its
settings, and get your changes with `modset update`.

## Before you share it

- Remove any `set:` addresses, which are other sets on your computer.
- Remove any `[override]` with a path on your computer. In a published modpack, `[override]` does nothing.
