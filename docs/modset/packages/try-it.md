# Try it before you publish

Make a set by hand, which uses your folder in place of the address the package will have. Save this as
`song-timer-test.toml` [with your sets](../sets/README.md#where-sets-are):

```toml
description = "Trying out song-timer."

[requires]
song-timer = "github:someone/song-timer"

[platform.any]

[override]
"github:someone/song-timer" = { path = "/home/me/song-timer" }
```

```
modset plan song-timer-test
modset apply song-timer-test
```

After you change something in the folder, apply again. When you're done, `modset unapply
song-timer-test`.

Write the file yourself instead of using `modset add`, which looks the address up straight away and
wouldn't find it. For a game or a loader that you haven't published either, add an override for each.

To test the archive itself, use `from` instead of `path`, with a `file:///` link:

```toml
description = "Trying out song-timer's zip."

[requires]
song-timer = "github:someone/song-timer"

[platform.any]

[override]
"github:someone/song-timer" = { from = "file:///home/me/song-timer.zip" }
```

The lock keeps the zip's checksum, so run `modset update song-timer-test` after you make a new one.
