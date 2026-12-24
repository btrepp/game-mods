# A modpack

A modpack is a mod that requires others and has no files of its own. A set of yours is one already, so if
you have one that works, it's nearly done:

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

- `game` is only there for `[values.game]`. Without that, leave it out: the mods say which game it is.
- Take out any `set:` addresses. They'd mean the other player's sets, not yours.
- Leave out `[override]`, which only counts in the set that's applied.

Commit it to a repo as `clans-pack/modset.toml`, and tell people its address, like `git+https://github.com/someone/song-mods#clans-pack`. When
you change it, they get that with `modset update`.
