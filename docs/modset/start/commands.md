# Commands

| Command | Does |
|---|---|
| `modset list [GAME]` | shows your sets and which are applied, for all games or one |
| `modset add SET MOD` | puts a mod in a set, or in a new one. A game's address says [which game it's for](../overrides/which-game.md) |
| `modset remove SET MOD` | takes a mod out of a set |
| `modset plan SET` | shows what `apply` would change |
| `modset apply SET` | makes the game match the set |
| `modset unapply SET` | takes the set's mods out of the game |
| `modset update SET` | picks the newest versions, for the next `apply` |
| `modset undo SET` | goes back to [before the last `update`](../sets/updating.md#going-back), for the next `apply` |
| `modset bisect SET` | [finds the version that broke it](../sets/updating.md#finding-what-broke-it), with your help |
| `modset lock FOLDER [MOD]` | writes down [the versions a mod needs](../packages/publish.md#lock-its-versions), if you're making one. All, or only `MOD` |
| `modset self-update` | gets the [newest modset](updating-modset.md) |
| `modset auto-update` | updates modset, and the sets that [update by themselves](../sets/updating.md#by-itself). modset does this once a day |
| `modset launch %command%` | starts a game with its mods. It goes in the game's [launch options](../sets/launch-options.md) |

Only `apply`, `unapply` and `bisect` change a game, and `launch` if its set updates by itself or you pick another. `MOD` is an [address](../format/addresses.md), like
`git+https://github.com/owner/repo#folder`.

With any command:

| Option | Is |
|---|---|
| `--config DIR` | the folder with your sets, instead of the [usual one](../sets/README.md#where-sets-are) |
| `--steam DIR` | Steam's folder, if modset doesn't find it |
