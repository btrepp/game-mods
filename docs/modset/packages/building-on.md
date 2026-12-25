# Building on someone else's mod

If a mod is nearly what you want, wrap it instead of forking it. Your package requires theirs, and only
has what's different. It's the decorator pattern, for mods.

People add yours and get both. When their mod updates, your changes go on top of the new version.

## Better defaults

Change the mod's settings, and the game's if it helps:

```toml
description = "big-notes, set up for a TV."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
big-notes = "github:someone/song-mods#big-notes"

[values.big-notes.config.Display]
Size = 3
```

Your values win over theirs, and a player's set wins over yours.

## Compatibility fixes

Say a game update broke the mod, and its author is away. If you can fix the file, share the fix as a patch,
without sharing their file:

```toml
description = "big-notes, fixed for the December update."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
big-notes = "github:someone/song-mods#big-notes"
bps = "github:btrepp/game-mods#bps"

[[platform.any.edits]]
file = "BepInEx/plugins/big-notes/BigNotes.dll"
tool = "bps"
with.patch = "BigNotes.bps"
```

`file` is its path in the game folder. `tool` is a name from `[requires]`, here for
[one that applies BPS patches](https://github.com/btrepp/game-mods/tree/main/src/mods/bps), which work on any kind of
file. `with.patch` is the patch, in your package.

Make it with [Flips](https://github.com/Alcaro/Flips), from the file before and after:

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

- A patch only fits the exact file it was made from. If their update changes that file, modset stops until
  you make a new patch, or drop it because they've fixed it.
- Two mods can't patch the same file, unless one requires the other. Its patch then goes on top.
- It can edit files from any mod, but not [the game's own](../start/limits.md) yet, or a mod the player
  [installed themselves](../overrides/installed-yourself.md).

Some tools aren't tied to an exact file, like
[pak-drop](https://github.com/btrepp/game-mods/tree/main/src/mods/pak-drop) for Unreal mods. Use one instead of a patch
if you can, as it keeps working when their mod updates. If there's no tool for what you need, [make one](tool.md).

You can also add files, with `files` as in [a mod of your own](your-mod.md).
