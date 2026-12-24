# Settings

Mods come with the settings they need. Your set can change those, or make others, for anything in its
`[requires]`:

```toml
description = "Random songs, with a console window."

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[platform.any]

[values.bepinex.config."Logging.Console"] # the name from [requires], its settings file, the section
Enabled = true
```

BepInEx would be installed anyway, as the mod requires it. It's listed here so that it has a name to
use in `[values]`. `config` is what BepInEx's package calls its settings file. The
[catalogue](../catalogue/README.md) says which files each package has.

A game's own settings work the same way, if its package has the file. Say which game it is, and use
`game` as the name:

```toml
description = "Clans, without motion blur."
game = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"

[platform.any]

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

Who wins, from last to first:

1. what a package says about its own settings
2. what a package that requires it says
3. what a set around that one says, and so on outwards

So your set always has the last word. If two mods next to each other disagree, modset stops and says
which setting it is. Require that package in your set and pick a value there.

`plan` shows settings that have changed since, and `apply` makes them again. The rest of the file
stays as it is. When nothing asks for a setting any more, its old value comes back, unless it was
changed since.

You can also edit a settings file that came with a mod, like UE4SS's `UE4SS-settings.ini`. From then
on it's yours: updates to the mod don't replace it, and uninstalling leaves it.
