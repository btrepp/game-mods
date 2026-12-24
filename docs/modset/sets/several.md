# Several sets for a game

On Linux, when a game has several sets, modset asks which one to use each time you start it from Steam. You can
use a controller, a mouse or a keyboard. `No mods` is there too. If you don't press anything for 10 seconds, it
starts with what you had last.

It asks if mods are [layered over the game](where-files-go.md), which is the default, and once you've applied one of
its sets. If you've changed a set since, apply it again for that.

Only one set is applied at a time. To switch without starting the game, or on other systems, apply another:

```
modset apply mercs-vr
```

That removes what only the old set had, and keeps what they share. Each set has its own lock, so
switching back gives you the same files.
