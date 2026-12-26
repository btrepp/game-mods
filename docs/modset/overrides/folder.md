# A folder on your computer

To [try a package before you publish it](../packages/try-it.md), use the folder its `modset.toml` is in:

```toml
[override]
"git+https://github.com/someone/song-timer" = { path = "/home/me/song-timer" }
```

A relative path starts from the folder your sets are in. On Windows, write paths in single quotes,
like `'C:\mods\song-timer'`.
