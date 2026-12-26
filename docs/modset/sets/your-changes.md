# Changing a mod's files

Edit the file where it's installed, and play until it's right. Then apply your set again:

```
modset apply tour
```

modset sees what you changed, and offers to keep it:

```
  your set tour can keep your changes to these, and use yours from now on:
    BepInEx/plugins/big-notes/layout.txt
  Keep them in your set? [y/N]
```

If you say yes, it copies the file to `tour-files`, next to your set, and adds it there:

```toml
[platform.any.files]
"tour-files/BepInEx/plugins/big-notes/layout.txt" = "BepInEx/plugins/big-notes/layout.txt"
```

Change it again in the game, and `apply` offers to keep that too.

- You don't get the mod's later changes to that file. To have the mod's own again, take the line out of your set, and
  delete your copy.
- If you say no, nothing changes. To go back to the mod's file, delete the changed one and apply again.
- It has to be in a terminal, so that it can ask.
- It doesn't offer this for a file that a [tool](../packages/tool.md) edits. Change the edit instead.
- For [settings](settings.md), put the values in your set. The rest of the file then stays the mod's.

On Linux, the mods' files are in [modset's folder](where-files-go.md), and not in the game's.

To share it, [send your set](../packages/modpack.md#send-it-to-a-friend) with that folder, or
[make a mod of it](../packages/building-on.md#changing-a-file-of-theirs).
