# Sets

A set is a list of mods for one game, in a file of yours. Every command except `list` takes one.

## Where sets are

| On | In |
|---|---|
| Linux, macOS | `~/.config/modset/sets/` |
| Windows | `%APPDATA%\modset\sets\` |

A set called `mercs-vr` is `mercs-vr.toml` in there. Names can have letters, digits, `-`, `_` and
`.`, but can't start with a `.`.

## Changing a set

`modset add` and `modset remove` change it for you, and keep the rest of the file as it was. Or edit
it yourself:

```toml
# ~/.config/modset/sets/mercs.toml
description = "Mercs with gyro aim."

[requires] # any short name = where the mod is
input = "github:btrepp/game-mods#mw5-mercs-steam-input"

[platform.any]
```

Either way, nothing happens to the game until you apply it:

```
modset plan mercs
modset apply mercs
```

You only list the mods you want. modset gets what they require, and removes it once nothing requires
it any more.

A set is a mod without files of its own, so it needs what every mod does: a `description` and a
`[platform.any]`. That says it's for any build of the game; the mods in it say which builds they have
files for. The [format reference](../format/sets.md) has everything else that can go in it.

## More

- [Several sets for a game](several.md)
- [Modpacks and sets in sets](in-sets.md)
- [Settings](settings.md)
- [Launch options](launch-options.md)
- [Updating and going back](updating.md)
- [Uninstalling](uninstalling.md)
- [When it stops](when-it-stops.md)
