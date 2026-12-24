# A game outside Steam

Say where it is with `game-path`:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/games/stage-tour" = { game-path = "/home/me/Games/STAGE TOUR" }
```

- Set launch options yourself.
- On Linux and macOS, mods that use `%LOCALAPPDATA%` or `%APPDATA%` don't work.
- Before you change the path, `unapply` the set.
