# Uninstalling

Quit the game first.

One mod:

```
modset remove mercs github:btrepp/game-mods#mw5-mercs-steam-input
modset apply mercs
```

All of a set's mods, keeping the set for later:

```
modset unapply mercs
```

To delete the set as well, `unapply` it, then delete its `.toml` and `.lock`.

To remove modset itself, `unapply` your sets, then delete the program and the `modset` folder that has
your sets. Also delete `~/.cache/modset` and `~/.local/state/modset` on Linux and macOS, or
`%LOCALAPPDATA%\modset` on Windows. The `downloads` folder in there can go at any time; modset gets
them again when it needs them. Leave `games` until your sets are unapplied, as it has
[what modset did](../format/records.md).

modset never removes files that it didn't write. That goes for ones you added yourself,
 and ones that a mod or the game made while playing. If you changed a file since
modset wrote it, it says so and leaves it.
