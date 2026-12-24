# Which game

The mods name their game, so usually you don't have to. If two mods have different addresses for the
same game, pick one in your set:

```toml
description = "Two mods that name the game differently."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
```
