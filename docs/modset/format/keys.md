# Top-level keys

These go before the first `[section]`.

| Key | Is |
|---|---|
| `description` | what it is, in a line. Every package needs one |
| `game` | the address of the game's package. A mod for several games, like a loader, leaves it out. So does a set, unless [it has to settle it](../overrides/which-game.md) |

Then the sections:

| Section | Is |
|---|---|
| `[requires]` | what it needs, as `name = "address"`. The names are yours and only mean something in this file. `self` and `game` are taken |
| `[platform.<build>]` | [what to install](platform-sections.md), for one build of the game |
| `[settings.<file>]` | [a settings file](settings.md) of its own. The name is yours, and other packages use it too |
| `[values.<name>.<file>]` | [values](settings.md) in a settings file of `self`, `game` or a package in `[requires]` |
| `[game]` | [facts about a game](game.md), only in its own package |
| `[override]` | [changes to other packages](sets.md). Only the one in the set you apply counts |
