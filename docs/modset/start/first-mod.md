# Your first mod

Quit the game, then:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

`stage-tour` is your name for the set, so call it what you like. `add` puts the mod in the set, and
makes the set if there isn't one. `apply` makes the game match it. The mod knows which game it's for.

This one needs a [Steam launch option](../sets/launch-options.md) on Linux. `apply` offers to restart Steam to
set it, or shows you what to paste. The mod won't load without it.

To take it out again:

```
modset unapply stage-tour
```

The [catalogue](../catalogue/README.md) has the line for each mod here.
