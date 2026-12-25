# Try it before you publish

Make a set that uses your folder instead of the package's address. Save this as `song-timer-test.toml`
[with your sets](../sets/README.md#where-sets-are):

```toml
description = "Trying out song-timer."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
song-timer = "github:someone/song-timer"

[override]
"github:someone/song-timer" = { path = "/home/me/song-timer" }
```

```
modset plan song-timer-test
modset apply song-timer-test
```

Apply again after each change. When you're done, run `modset unapply song-timer-test`.

`modset add` doesn't work for this, because it looks the address up. If the game or loader isn't
published either, override those too.

To test the archive itself, use `from` instead of `path`, with a `file:///` link:

```toml
description = "Trying out song-timer's zip."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
song-timer = "github:someone/song-timer"

[override]
"github:someone/song-timer" = { from = "file:///home/me/song-timer.zip" }
```

After you make a new zip, run `modset update song-timer-test`.
