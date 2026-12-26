# uevr-loader

Starts [UEVR](https://github.com/praydog/UEVR) with an Unreal game, without an injector. Without a headset, the game is flat.

Mods can require it, like [mw5-mercs-vr](../mw5-mercs-vr/), and say where the game's program is:

```toml
[requires.uevr-loader]
mod = "git+https://github.com/btrepp/game-mods#dist/mods/uevr-loader"
in = "TheirGame/Binaries/Win64"
```

It's a `version.dll` that loads UEVR from the `uevr` folder next to it, once the game is at its main menu. Its log is
`uevr_loader.log`, in the same place.
