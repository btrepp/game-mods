# Keys of a game

These go in the `game.toml`.

| Key | Is |
|---|---|
| `description` | the game's name. Required |
| `tags` | words to group it by, like its engine: `["unreal"]` |
| `steam` | its Steam app ID. Without one, players have to give a `game-path` |
| `exe-dir` | the folder in the game folder that has its program. [`%EXE_DIR%`](paths.md) in mods is this |
| `[requires]` | the [tools](../packages/tool.md) for its settings files, as `name = "address"` |
| `[settings.<file>]` | [a settings file](settings.md) that mods can change |
