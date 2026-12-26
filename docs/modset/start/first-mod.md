# Your first mod

```
modset add stage-tour git+https://github.com/btrepp/game-mods#dist/mods/stage-tour-random-song
modset apply stage-tour
```

`stage-tour` is the name of the set, and can be anything. `add` puts the mod in it, and `apply`
installs it.

On Linux, Steam starts the game [through modset](../sets/launch-options.md). `apply` offers to set that up.

To uninstall:

```
modset unapply stage-tour
```

The [catalogue](https://btrepp.github.io/game-mods/catalogue/) has more mods.
