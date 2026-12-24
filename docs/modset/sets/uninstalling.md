# Uninstalling

One mod:

```
modset remove mercs github:btrepp/game-mods#mw5-mercs-steam-input
modset apply mercs
```

All the set's mods:

```
modset unapply mercs
```

You can then delete the set's `.toml` and `.lock`, or keep them for later.

modset leaves files that it didn't write, and ones you changed since.

## modset itself

`unapply` your sets, then delete the program and these folders:

- Linux and macOS: `~/.config/modset`, `~/.cache/modset`, `~/.local/state/modset` and
  `~/.local/share/modset`
- Windows: `%APPDATA%\modset` and `%LOCALAPPDATA%\modset`
