# Mods you download yourself

modset can't log in to sites like Nexus. If a mod comes from one, `apply` offers to open its page. Download the file
there, and `apply` goes on by itself once it's in your browser's downloads folder.

modset keeps a copy, so you can delete yours. It only looks at zip, 7z and gz files from the last day, on your
computer, and only when it needs one.

## Putting it there yourself

If you say no, or the file is somewhere else, put it in this folder yourself, without unpacking it:

| On | In |
|---|---|
| Linux, macOS | `~/.local/share/modset/manual/` |
| Windows | `%LOCALAPPDATA%\modset\manual\` |

Then `apply` again. modset installs, updates and removes the mod like any other.

- The file can have any name. modset finds it by its checksum.
- It has to be the exact version that the package is for.
- Leave it there. modset needs it each time you apply.

This also works for a download that's gone from its site, if you still have the file.

If you'd rather install the mod yourself too, make it
[external](../overrides/installed-yourself.md).
