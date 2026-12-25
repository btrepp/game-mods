# Keys of a mod

These go in the `modset.toml`, before the first `[section]`.

| Key | Is |
|---|---|
| `description` | one line about it. Required |
| `game` | the address of the game's package. Or `"./game.toml"`, for [one next to it](../packages/game.md#while-youre-trying-things-out). A mod for several games leaves it out. Sets [rarely need it](../overrides/which-game.md) |
| `tags` | words to group it by, like `["loader"]`. Any you like, with `a`-`z`, `0`-`9` and `-` |
| `folder` | for a mod that has to be [put in a folder](#putting-a-package-in-a-folder): which one that is, in words |
| `tool` | the program in it, if it's [a tool](../packages/tool.md) |

Then the sections:

| Section | Is |
|---|---|
| `[args.<name>]`, `[with.<name>]` | for a tool, which needs at least one: [what it takes](../packages/tool.md#saying-what-it-takes) |
| `[requires]` | what it needs, as `name = "address"`, or [with a folder](#putting-a-package-in-a-folder). The names are only for this file, and can't be `self` or `game` |
| `[platform.<build>]` | [what to install](platform-sections.md), for one build of the game |
| `[settings.<file>]` | [a settings file](settings.md) of its own. Other packages use the name too |
| `[values.<name>.<file>]` | [values](settings.md) in a settings file of `self`, `game` or a package in `[requires]` |
| `[override]` | [changes to other packages](sets.md). Only works in the set you apply |

## Putting a package in a folder

A package's files go in the game folder, by the paths it has. To put all of it in another folder, say so where you
require it:

```toml
[requires]
ue4ss = { mod = "git+https://github.com/btrepp/game-mods#src/mods/ue4ss", in = "TheirGame/Binaries/Win64" }
```

Its files, edits and settings files then start there. Paths with `%LOCALAPPDATA%` or `%APPDATA%` stay as they are.

- `in` is from the folder that your own package is in. That's the game folder, unless something puts yours elsewhere.
- Others that require the same package needn't say it again.
- If two put it in different folders, whatever requires both can say which. Otherwise modset stops.
- With `folder = "…"`, a package says that it has to be put somewhere. modset stops if nothing does, and shows that text.
