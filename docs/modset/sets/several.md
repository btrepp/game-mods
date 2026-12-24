# Several sets for a game

A game has whichever set you applied last. To switch, apply another:

```
modset apply mercs
modset apply mercs-vr
```

The second one removes what only `mercs` had, puts back the settings it changed, and leaves what they
share. Each set remembers exactly which downloads were picked for it, so going back gives you the
same files.

`modset list` shows your sets under each game, and marks the applied one. A set you wrote by hand is
under "Not for a game yet" until you `apply` or `update` it.
