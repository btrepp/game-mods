# offline

Starts a game without a network, so that a modded game can't end up in multiplayer. Linux only.

A game's package can require it:

```toml
[requires]
offline = "git+https://github.com/btrepp/game-mods#src/mods/offline"
```

To play online anyway, [turn it off](https://btrepp.github.io/game-mods/overrides/off.html) in your set.

- It needs [bubblewrap](https://github.com/containers/bubblewrap), or the game won't start.
- The game can't reach Steam either. Some may not start, or have no achievements or cloud saves.
- Anti-cheat could still look at the game's files.
- If another mod has a launch command too, put one that does both
  [in your set](https://btrepp.github.io/game-mods/sets/launch-options.html).
