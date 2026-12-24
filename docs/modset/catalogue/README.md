# Catalogue

The mods and games in the [game-mods](https://github.com/btrepp/game-mods) repo. To install
a mod, quit the game, run the `modset add` line of the mod, then `modset apply` with the same set:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

`apply` downloads the mod and what it requires, and makes the game match the set. `modset plan` shows
what that would change. You can use any name for the [set](../sets/README.md), and put several mods for a game
in one. You don't add games, or the loaders that mods need: they come with the mods.

modset has only installed the MechWarrior 5: Clans mods in the real game, on Linux. It has only
installed the others in stand-in game folders. No mod has been installed in a real game on Windows or
macOS yet.

<!-- packages -->

The list is on [the documentation site](https://btrepp.github.io/game-mods/catalogue/). The
definitions they're made from are in
[src/mods](https://github.com/btrepp/game-mods/tree/main/src/mods).
