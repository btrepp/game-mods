# Updating and going back

```
modset update mercs
modset apply mercs
```

Nothing updates until you do this. The exact downloads are in `mercs.lock`, next to `mercs.toml`.

To be able to go back, copy the lock before you update. To go back, restore the copy and apply. That
works while the old files are still online or in modset's cache.

The lock doesn't cover packages from a local folder, or the sets themselves.

If Steam has updated the game since your last `apply`, `plan` and `apply` say so.
