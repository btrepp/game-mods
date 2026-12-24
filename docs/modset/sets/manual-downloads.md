# Mods you download yourself

modset can't log in to sites like Nexus. If a mod comes from one, `apply` stops and says which page it's
on. Download it from there and put it in this folder, without unpacking it:

| On | In |
|---|---|
| Linux, macOS | `~/.local/share/modset/manual/` |
| Windows | `%LOCALAPPDATA%\modset\manual\` |

Then `apply` again. modset installs, updates and removes the mod like any other.

- The file can have any name. modset finds it by its checksum.
- It has to be the exact version that the package is for.
- Leave it there. modset doesn't keep a copy, and needs it each time you apply.

This also works for a download that's gone from its site, if you still have the file.

If you'd rather install the mod yourself too, make it
[external](../overrides/installed-yourself.md).
