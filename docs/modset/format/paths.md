# Paths

Paths use `/`, on Windows too. They're in the game folder, unless they start with one of these:

| Start | Is |
|---|---|
| `%EXE_DIR%/` | the folder with the game's program, which is `exe-dir` in the game's package |
| `%LOCALAPPDATA%/` | the player's local app data. For a Windows game on Linux, that's in its Proton prefix |

They can't have `..`, `\` or `:`, or go through a symlink. So a package can't put files anywhere else.
