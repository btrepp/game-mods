# offline

Starts a game with no network, so that a modded game can't end up in multiplayer. It's a simple default for any game. A
game's package can require it, or a better one made for that game:

```toml
[requires]
offline = "git+https://github.com/btrepp/game-mods#src/mods/offline"
```

To play online anyway, [turn it off](https://btrepp.github.io/game-mods/overrides/off.html) in your set.

- It's a help and not a promise. Anti-cheat could still look at a game's files.
- Only on Linux, with [bubblewrap](https://github.com/containers/bubblewrap) installed. Without that, the game doesn't
  start at all.
- The game also can't reach Steam over the network on your own computer. Some may not start, or go without achievements
  and cloud saves. It hasn't been tried with a real game yet.
- If another mod also starts the game with a command of its own, modset stops. Put one that does both in your set, as in
  [Launch options](https://btrepp.github.io/game-mods/sets/launch-options.html).
