# Which game

You don't have to say: the mods name their game. All the mods in a set have to come to the same one.

If two mods name the same game by different addresses, put the one to use in your set, before
`[requires]`:

```toml
description = "Two mods that name the game differently."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
```
