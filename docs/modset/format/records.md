# What it keeps track of

For each game, modset has a file with what it did: the files it wrote with their checksums, the settings
it changed with their old values, the launch option it set or showed you, which set is applied, and the
game's Steam build at the time. They're in:

- `~/.local/state/modset/games` on Linux and macOS
- `%LOCALAPPDATA%\modset\games` on Windows

In the game folder, there's only what the mods have.

Don't delete these files. Without them, modset doesn't know which files are its own, and won't change or
remove them. They go away by themselves when there's nothing left to keep track of.
