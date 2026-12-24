# Settings

Your set can change the settings of anything in its `[requires]`:

```toml
description = "Random songs, with a console window."

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[platform.any]

[values.bepinex.config."Logging.Console"] # the name from [requires], its settings file, the section
Enabled = true
```

BepInEx is only listed to give it a name for `[values]`. `config` is what its package calls its settings
file. The [catalogue](../catalogue/README.md) has each package's files.

For the game's own settings, set `game` and use that as the name:

```toml
description = "Clans, without motion blur."
game = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"

[platform.any]

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

Your set wins over the mods in it, and a mod wins over what it requires. If two mods disagree, modset
stops and names the setting. Pick a value in your set.

modset leaves the rest of the file alone. When nothing sets a value any more, the old one comes back,
unless you changed it since.

You can also edit a settings file that came with a mod. From then on it's yours: updates don't replace
it, and uninstalling leaves it.
