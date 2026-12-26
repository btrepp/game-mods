# Uninstalling

One mod:

```
modset remove mercs git+https://github.com/btrepp/game-mods#dist/mods/mw5-mercs-steam-input
modset apply mercs
```

All the set's mods:

```
modset unapply mercs
```

You can then delete the set's `.toml` and `.lock`, and its `-files` folder and the one in `old-locks` if it has them. Or keep them
for later.

modset leaves files that it didn't write, and ones you changed since. On Linux it says
[where they are](where-files-go.md).

## modset itself

`unapply` your sets, and make sure their launch options are cleared. Move any
[saves](where-files-go.md) you want to keep. Then delete the program and these folders:

- Linux and macOS: `~/.config/modset`, `~/.cache/modset`, `~/.local/state/modset` and
  `~/.local/share/modset`
- Windows: `%APPDATA%\modset` and `%LOCALAPPDATA%\modset`
