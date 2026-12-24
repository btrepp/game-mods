# Updating and going back

`mercs.lock`, next to `mercs.toml`, has the exact download and checksum of every package. That's why
nothing changes until you ask for newer ones:

```
modset update mercs
modset apply mercs
```

There's no command to go back, so keep a copy of the lock before you update. To go back, put the copy
in place of the new one and apply. That works for as long as the old files are still online, or in
modset's cache.

Packages from a local folder aren't in the lock: you get whatever is in the folder. The set files
themselves aren't either.

If Steam has updated the game since your last `apply`, `plan` and `apply` say so, in case a mod no
longer works with it.
