# Settings

Your set can change the settings of anything in its `[requires]`:

```toml
description = "Random songs, with a console window."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[values.bepinex.config."Logging.Console"] # the name from [requires], its settings file, the section
Enabled = true
```

BepInEx is only listed to give it a name for `[values]`. `config` is what its package calls its settings
file. The [catalogue](https://btrepp.github.io/game-mods/catalogue/) has each package's files.

For the game's own settings, the name is `game`:

```toml
description = "Clans, without motion blur."
game = "git+https://github.com/btrepp/game-mods#src/games/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

Your set wins over the mods in it, and a mod wins over what it requires. If two mods disagree, modset
stops and shows what it's about. Pick a value in your set.

The rest of the file stays as it is. When nothing sets a value any more, the old one comes back,
unless you changed it since.

You can also edit a settings file that came with a mod. From then on it's yours: updates don't replace
it, and uninstalling leaves it.
