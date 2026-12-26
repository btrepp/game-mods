# Paths

Paths use `/`, on Windows too. They start in the game folder, or in the one that the package is
[put in](keys.md#putting-a-package-in-a-folder). Unless they start with one of these:

| Start | Is |
|---|---|
| `%LOCALAPPDATA%/` | the player's local app data. For a Windows game on Linux, that's in its Proton prefix |
| `%APPDATA%/` | the same, but the roaming one |

Only the game sees files that are [layered over its folder](../sets/where-files-go.md). If Steam or another program has to
read one too, put it in app data.

They can't have `..`, `\` or `:`, or go through a symlink.
