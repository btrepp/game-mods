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
| `[requires]` | what it needs, as `name = "address"`, or [with a folder](#putting-a-package-in-a-folder) if it takes one, or [a version](#staying-at-a-version). The names are only for this file, and can't be `self` or `game` |
| `[platform.<build>]` | [what to install](platform-sections.md), for one build of the game |
| `[settings.<file>]` | [a settings file](settings.md) of its own. Other packages use the name too |
| `[values.<name>.<file>]` | [values](settings.md) in a settings file of `self`, `game` or a package in `[requires]` |
| `[override]` | [changes to other packages](sets.md). Only works in the set you apply |

## Putting a package in a folder

A [mod for any game](../packages/any-game.md) doesn't know where it goes. Say so where you require it:

```toml
[requires.ue4ss]
mod = "git+https://github.com/btrepp/game-mods#src/mods/ue4ss"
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

## Staying at a version

You get the newest version of what you require. If that breaks something, stay at one that works:

```toml
[requires.bepinex]
mod = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"
in = "."
at = "f29a5d95df3526f576254a10d99d229ae7cf840c"
```

| For | `at` is |
|---|---|
| `git+https://…` | a commit, with all 40 digits |
| `github:…` | the release's tag, like `v1.2` |

- `modset update` leaves it there, and updates the rest.
- If two disagree, whatever requires both can say, like your set. Otherwise modset stops.
- A mod that an [override](sets.md) gets from somewhere else isn't held back.

Take it out again once a newer one works. A later modset may not be able to read a very old package.
