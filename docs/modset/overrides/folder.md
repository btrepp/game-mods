# A folder on your computer

`path` uses a folder with a `modset.toml` in it. It's for
[trying a package before you publish it](../packages/try-it.md):

```toml
[override]
"github:someone/song-timer" = { path = "/home/me/song-timer" }
```

A relative path starts from the folder your sets are in. On Windows, write paths in single quotes,
like `'C:\mods\song-timer'`.
