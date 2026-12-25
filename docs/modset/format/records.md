# What it keeps track of

For each game, modset records the files it wrote, how to put back settings it changed, which of the game's own files
are changed or out of the way, the launch option and the applied set. The records are in:

- `~/.local/state/modset/games` on Linux and macOS
- `%LOCALAPPDATA%\modset\games` on Windows

The [launch commands](../sets/launch-options.md#commands-from-mods) you agreed to are in `agreed-commands.json`, next to
that folder.

Why a set couldn't [update by itself](../sets/updating.md#by-itself) is in `held-updates.json`, also there.

The [tools](../packages/tool.md) that changed settings are in `tools`, also next to it, as they're needed to put those back.

Don't delete these records while mods are installed. Without them, modset can't update or remove its files.
