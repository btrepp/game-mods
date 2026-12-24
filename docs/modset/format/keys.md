# Top-level keys

These go before the first `[section]`.

| Key | Is |
|---|---|
| `description` | one line about it. Required |
| `game` | the address of the game's package. Leave it out for several games. Sets [rarely need it](../overrides/which-game.md) |

Then the sections:

| Section | Is |
|---|---|
| `[requires]` | what it needs, as `name = "address"`. The names are only for this file, and can't be `self` or `game` |
| `[platform.<build>]` | [what to install](platform-sections.md), for one build of the game |
| `[settings.<file>]` | [a settings file](settings.md) of its own. Other packages use the name too |
| `[values.<name>.<file>]` | [values](settings.md) in a settings file of `self`, `game` or a package in `[requires]` |
| `[game]` | [facts about a game](game.md), only in its own package |
| `[override]` | [changes to other packages](sets.md). Only works in the set you apply |
