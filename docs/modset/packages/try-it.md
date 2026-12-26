# Try it before you publish

If your mod requires others, or names a game, [lock their versions](publish.md#lock-its-versions) first:

```
modset lock /home/me/song-timer
```

Then make a set that uses your folder instead of the package's address. Save this as `song-timer-test.toml`
[with your sets](../sets/README.md#where-sets-are):

```toml
description = "Trying out song-timer."

[requires]
song-timer = "git+https://github.com/someone/song-timer"

[override]
"git+https://github.com/someone/song-timer" = { path = "/home/me/song-timer" }
```

```
modset plan song-timer-test
modset apply song-timer-test
```

Apply again after each change. When you're done, run `modset unapply song-timer-test`.

`modset add` doesn't work for this, because it looks the address up. If the game or loader isn't
published either, override those too.

To test a build before you upload it, point the `source.url` at the file on your computer for now, like
`file:///home/me/song-timer.zip`.
