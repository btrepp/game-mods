# Keys of a mod

These go in the `modset.toml`, before the first `[section]`.

| Key | Is |
|---|---|
| `description` | one line about it. Required |
| `game` | the address of the game's package. Or `"./game.toml"`, for [one next to it](../packages/game.md#while-youre-trying-things-out). A mod for several games leaves it out. Sets [rarely need it](../overrides/which-game.md) |
| `tags` | words to group it by, like `["vr"]`. Any you like, with `a`-`z`, `0`-`9` and `-` |
| `tool` | the program in it, if it's [a tool](../packages/tool.md) |

Then the sections:

| Section | Is |
|---|---|
| `[in]` | for a mod with files and no `game`: [which folder it goes in](#putting-a-package-in-a-folder) |
| `[args.<name>]`, `[with.<name>]` | for a tool, which needs at least one: [what it takes](../packages/tool.md#saying-what-it-takes) |
| `[requires]` | what it needs, as `name = "address"`, or [with a folder](#putting-a-package-in-a-folder) if it takes one. Their versions are in the [`modset.lock`](lock.md#in-a-mod). The names are only for this file, and can't be `self` or `game` |
| `[platform.<build>]` | [what to install](platform-sections.md), for one build of the game |
| `[settings.<file>]` | [a settings file](settings.md) of its own. Other packages use the name too |
| `[values.<name>.<file>]` | [values](settings.md) in a settings file of `self`, `game` or a package in `[requires]` |
| `[override]` | [changes to other packages](sets.md). Only works in the set you apply |

## Putting a package in a folder

A [mod for any game](../packages/any-game.md) doesn't know where it goes. Say so where you require it:

```toml
[requires.ue4ss]
mod = "git+https://github.com/btrepp/game-mods#dist/mods/ue4ss"
in = "TheirGame/Binaries/Win64"
```

- `in` starts from your own package's folder. The top of the game folder is `"."`.
- If two disagree, whatever requires both can say. Otherwise modset stops.

Mods with files and no `game` need this, and others can't have it. They say what folder to give:

```toml
[in]
description = "the folder with the game's program"
example = "TheirGame/Binaries/Win64"
```
