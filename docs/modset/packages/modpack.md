# A modpack

A modpack is a set that you share:

```toml
description = "Clans with a controller: gyro aim and the game's own actions in Steam."
game = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"
console = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans-console-mode"

[platform.any]

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

- Only set `game` if you use `[values.game]`.
- Remove any `set:` addresses, which are sets on your computer.
- Remove `[override]`, which does nothing in a modpack.

Commit it to a git repo as `clans-pack/modset.toml`. Its address is then
`git+https://github.com/someone/song-mods#clans-pack`.
