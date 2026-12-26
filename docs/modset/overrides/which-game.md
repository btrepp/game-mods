# Which game

Mods say which game they're for, so usually your set doesn't have to.

## Mods for several games

Some mods work with several games. If your set only has those, add the game too, by its address:

```
modset add tour git+https://github.com/btrepp/game-mods#src/games/stage-tour
modset add tour git+https://github.com/btrepp/game-mods#src/mods/offline
```

That puts it in the set as `game`. The [catalogue](https://btrepp.github.io/game-mods/catalogue/) has the addresses.

## Mods that name different games

If two mods have different addresses for their game, modset stops. If it's the same game, pick one in your set:

```toml
description = "Two mods that name the game differently."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
random-song = "git+https://github.com/btrepp/game-mods#dist/mods/stage-tour-random-song"
```

Your set goes over what its mods say, and modset tells you which ones named another.
