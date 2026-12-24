# What it keeps track of

For each game, modset records the files it wrote, the old values of settings it changed, the launch option
and the applied set. The records are in:

- `~/.local/state/modset/games` on Linux and macOS
- `%LOCALAPPDATA%\modset\games` on Windows

Don't delete these records while mods are installed. Without them, modset can't update or remove its files.
