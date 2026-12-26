# Building on someone else's mod

If a mod is nearly what you want, wrap it instead of forking it. Your package requires theirs, and only
has what's different. It's the decorator pattern, for mods.

People add yours and get both, in the versions that you tried together.

## Better defaults

Change the mod's settings, and the game's if it helps:

```toml
description = "big-notes, set up for a TV."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
big-notes = "git+https://github.com/someone/song-mods#big-notes"

[values.big-notes.config.Display]
Size = 3
```

Your values win over theirs, and a player's set wins over yours.

## Changing a file of theirs

There are three ways. Use the first that can do it:

1. **Set its values**, as above, if their package has it in its `[settings]`.
2. **Edit it with a [tool](tool.md)**, so that the rest of the file stays theirs. ini and JSON files don't have to be in
   their `[settings]` for that:

   ```toml
   [requires]
   big-notes = "git+https://github.com/someone/song-mods#big-notes"
   ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

   [[platform.any.edits]]
   file = "BepInEx/plugins/big-notes/layout.ini"
   tool = "ini"
   args.Display = { Size = 3 }
   ```

3. **Replace it.** Have a file of your own go to the same place:

   ```toml
   [platform.any]
   files."layout.txt" = "BepInEx/plugins/big-notes/layout.txt"
   ```

   Yours is used, as your mod requires theirs, and `plan` says so. You won't get their later changes to that file, so
   look at it again when you [move to a newer version](#when-theirs-changes).

All of these work in a [set](../sets/README.md) too, so you can try it there first.

## Compatibility fixes

Say a game update broke the mod, and its author is away. If you can fix the file, share the fix as a patch,
without sharing their file:

```toml
description = "big-notes, fixed for the December update."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
big-notes = "git+https://github.com/someone/song-mods#big-notes"
bps = "git+https://github.com/btrepp/game-mods#dist/mods/bps"

[[platform.any.edits]]
file = "BepInEx/plugins/big-notes/BigNotes.dll"
tool = "bps"
with.patch = "BigNotes.bps"
```

`file` is its path in the game folder. `tool` is a name from `[requires]`, here for
[one that applies BPS patches](https://github.com/btrepp/game-mods/tree/main/dist/mods/bps), which work on any kind of
file. `with.patch` is the patch, in your package.

Make it with [Flips](https://github.com/Alcaro/Flips), from the file before and after:

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

- A patch only fits the exact file it was made from. If their update changes that file, modset stops until
  you make a new patch, or drop it because they've fixed it.
- Two mods can't patch the same file, unless one requires the other. Its patch then goes on top.

## When theirs changes

People get the version of their mod that's in [your lock](publish.md#lock-its-versions). When there's a newer one, try
your mod with it, and run `modset lock` again. If it breaks something for yours, leave the lock as it is.

## The game's own files

An edit works the same on a file of the game: give its path as `file`. The original stays, and comes back when you
uninstall the mod.

- Steam updates change these more often than mods change theirs. modset makes the edit again from the new file, and if a
  patch doesn't fit that, it stops until there's a new one. On Linux, it won't start the game with an old copy.
- Only change what you have to. Some games check their files, and anti-cheat can ban players for a changed one.
- If the game would do without a file, like an intro video, [`hide`](../format/platform-sections.md) it instead. That
  doesn't depend on what's in it.
- If mods change [settings](../sets/settings.md) in a file of the game, others can't edit it.

## Without a patch

Some tools aren't tied to an exact file, like
[pak-drop](https://github.com/btrepp/game-mods/tree/main/dist/mods/pak-drop) for Unreal mods. Use one instead of a patch
if you can, as it keeps working when their mod updates. If there's no tool for what you need, [make one](tool.md).

You can also add files, with `files` as in [a mod of your own](your-mod.md).
