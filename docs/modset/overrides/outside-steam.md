# A game outside Steam

Give the game's package a `game-path`:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/stage-tour" = { game-path = "/home/me/Games/STAGE TOUR" }
```

To move to another copy later, `unapply` the set first, or the old copy keeps its files.

For these games, launch options are yours to set. On Linux and macOS, mods with files or settings in
`%LOCALAPPDATA%` don't work, as modset only knows where that is for Steam's games.
