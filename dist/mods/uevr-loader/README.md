# uevr-loader

Starts [UEVR](https://github.com/praydog/UEVR) with an Unreal game, without an injector. It's a `version.dll`
next to the game's program that loads UEVR from the `uevr` folder there, once the game gets to its main menu.
Loading it earlier froze MechWarrior 5: Mercenaries, the only game it's been tried in.

Mods can require it, like [mw5-mercs-vr](../mw5-mercs-vr/), and say where the game's program is:

```toml
[requires.uevr-loader]
mod = "git+https://github.com/btrepp/game-mods#dist/mods/uevr-loader"
in = "TheirGame/Binaries/Win64"
```

- Without a headset it leaves UEVR out, so the game is flat.
- What it did is in `uevr_loader.log`, next to the game's program.
- It hides XInput from UEVR, which could freeze the game under Proton.
