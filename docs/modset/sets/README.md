# Sets

A set is a file with the mods you want for one game.

## Where sets are

| On | In |
|---|---|
| Linux, macOS | `~/.config/modset/sets/` |
| Windows | `%APPDATA%\modset\sets\` |

The set `mercs` is `mercs.toml` in there. Names can have letters, digits, `-`, `_` and `.`, but can't
start with a `.`.

## Changing a set

Use `modset add` and `modset remove`, or edit the file:

```toml
# ~/.config/modset/sets/mercs.toml
description = "Mercs with gyro aim."
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-mercs" # whose folder the mods go in

[requires] # any short name = where the mod is
input = "github:btrepp/game-mods#mw5-mercs-steam-input"
```

Then see what would change, and do it:

```
modset plan mercs
modset apply mercs
```

Only list the mods you want. modset gets what they require, and removes it when nothing needs it.

Every set needs a `description` and its [`game`](../overrides/which-game.md). `add` fills both in. The [format reference](../format/sets.md) has the
rest.

## More

- [Several sets for a game](several.md)
- [Modpacks and sets in sets](in-sets.md)
- [Settings](settings.md)
- [Where the files go](where-files-go.md)
- [Launch options](launch-options.md)
- [Mods you download yourself](manual-downloads.md)
- [Updating and going back](updating.md)
- [Uninstalling](uninstalling.md)
- [When it stops](when-it-stops.md)
