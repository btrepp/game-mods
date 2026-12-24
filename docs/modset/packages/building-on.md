# Building on someone else's mod

If a mod is nearly what you want, you don't have to fork it, or share its files. Wrap it in one of your
own, which requires it and has only what's different. If you write programs, it's the decorator pattern.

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

People add yours, and get theirs with it. Your values win over the ones it comes with. When their mod
has an update, `modset update` gets that too, and yours still goes on top. Somebody else can wrap yours in
the same way, and a player's set has the last word over all of them.

## Patches

The patch is a BPS file, which works for any kind of file. [Flips](https://github.com/Alcaro/Flips) makes
one from the file before and after:

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

A patch is only for the exact file that it was made from. If big-notes has an update that changes that
file, modset says that the patch is for another version, and changes nothing. Then make a new patch, or
leave it out if they've fixed it.

A file can only be patched by one mod. modset doesn't patch the game's own files, or those of a mod that
the player [installed themselves](../overrides/installed-yourself.md).
