# Updating and going back

```
modset update mercs
modset apply mercs
```

Nothing updates until you do this. The exact downloads are in `mercs.lock`, next to `mercs.toml`.

## Going back

If a new version doesn't work, go back to the ones from before the last `update`:

```
modset undo mercs
modset apply mercs
```

Run `undo` again to go back another update. Mods you added since keep their versions, and your set's own
file isn't changed. To have the newest again, use `update`.

It works while the old files are still online or in modset's cache.

## What isn't locked

The lock doesn't cover packages from a local folder, or the sets themselves.

If Steam has updated the game since your last `apply`, `plan` and `apply` say so.
