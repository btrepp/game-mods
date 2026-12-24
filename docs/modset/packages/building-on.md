# Building on someone else's mod

If a mod is nearly what you want, wrap it instead of forking it. Your package requires theirs, and only
has what's different. It's the decorator pattern, for mods.

```toml
description = "big-notes, but bigger, and working on the newest version."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires]
big-notes = "github:someone/song-mods#big-notes"

[platform.any]
files."extra-notes.png" = "BepInEx/plugins/big-notes/extra-notes.png" # add a file
patches."BepInEx/plugins/big-notes/BigNotes.dll" = "BigNotes.bps" # change one of its files

[values.big-notes.config.Display] # change its settings
Size = 3
```

People add yours and get both. Your values win over theirs, and a player's set wins over yours. When
their mod updates, your changes go on top of the new version.

## Patches

Patches are BPS files, and work on any file. Make one with [Flips](https://github.com/Alcaro/Flips):

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

- A patch only fits the exact file it was made from. If an update changes that file, modset stops until you
  make a new patch or remove it.
- Only one mod can patch a file.
- modset doesn't patch the game's own files, or a mod the player
  [installed themselves](../overrides/installed-yourself.md).
