# Commands

| Command | Does |
|---|---|
| `modset list [GAME]` | shows your sets by game, and which are applied. With part of a game's name, only shows that game's |
| `modset add SET MOD` | puts a mod in a set, and makes the set if need be |
| `modset remove SET MOD` | takes it out of the set |
| `modset plan SET` | shows what `apply` would change |
| `modset apply SET` | makes the game match the set, instead of any other |
| `modset unapply SET` | takes its mods out of the game, but keeps the set |
| `modset update SET` | picks the newest releases, for the next `apply` |

Only `apply` and `unapply` change a game. A mod is given by [where it is](../format/addresses.md), like
`github:owner/repo`.

These can go with any command:

| Option | Is |
|---|---|
| `--config DIR` | the folder with your sets, instead of the [usual one](../sets/README.md#where-sets-are) |
| `--steam DIR` | Steam's folder, if modset doesn't find it |
