# Which game

Every set says which game it's for. That's where its mods go: paths in a mod start at the game's folder, which modset
gets from Steam, or from [you](outside-steam.md).

```toml
description = "Random songs."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"
```

`modset add` fills it in from the first mod. Some mods, like loaders, work with several games. If you start with one of
those, add the game first:

```
modset add tour git+https://github.com/btrepp/game-mods#src/games/stage-tour
modset add tour git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp
```

The [catalogue](https://btrepp.github.io/game-mods/catalogue/) has the addresses of games.

## If a mod names another one

Your set goes over what its mods say. If a mod names another address as its game, `add`, `plan` and `apply` say so. It
can be the same game, described by someone else. If it isn't, take the mod out.
