# pak-drop

A [tool](https://btrepp.github.io/game-mods/packages/tool.html) that drops files from an Unreal pak, of another mod or
of the game itself. To add or replace files, ship a pak of your own that loads later. That can't take anything away, and this can.
[mw5-mercs-vr](../mw5-mercs-vr/) uses it.

```toml
[requires]
pak-drop = "git+https://github.com/btrepp/game-mods#dist/mods/pak-drop"

[[platform.windows-x64.edits]]
file = "TheirGame/Content/Paks/~mods/SomeMod_P.pak"
tool = "pak-drop"
args.drop = ["TheirGame/AssetRegistry.bin", "TheirGame/Content/Old"]
```

- `drop` has files, or folders to drop everything in. Paths are as `repak list` of
  [repak](https://github.com/trumank/repak) shows them. Capitals don't matter.
- One that isn't in the pak is left out quietly, as it's already how you want it. So check your spelling.
- When their mod updates, this still works, unlike a patch.
- It only takes paks of version 11, from Unreal 4.26 on, and not ones with an encrypted index.
- If the game's own paks have a `.sig` file next to them, they're signed, and the game may refuse a changed one.
- The pak only gets a new index. What was dropped still takes up space in it, but the game doesn't see it.

To do it without modset, unpack the pak with repak, delete the files, and pack it again.
