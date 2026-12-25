# bps

A [tool](https://btrepp.github.io/game-mods/packages/tool.html) that applies BPS patches. With it, a mod can change
any file of another mod, without sharing the original. [mw5-mercs-vr](../mw5-mercs-vr/) uses it.

```toml
[requires]
bps = "github:btrepp/game-mods#bps"

[[platform.any.edits]]
file = "BepInEx/plugins/big-notes/BigNotes.dll"
tool = "bps"
with = "BigNotes.bps"
```

Make a patch with [Flips](https://github.com/Alcaro/Flips), from the file before and after:

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

A patch only fits the exact file it was made from. For any other, the tool stops and says so.

To apply one without modset, use Flips too.
