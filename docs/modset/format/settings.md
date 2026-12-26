# Settings and values

A package says which settings files it has, and gives each a name:

```toml
[requires]
ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

[settings.engine]
path = "%LOCALAPPDATA%/TheirGame/Saved/Config/Windows/Engine.ini"
tool = "ini"
```

| Key | Is |
|---|---|
| `path` | [where it is](paths.md) |
| `tool` | the [tool](../packages/tool.md) that changes it, by its name in `[requires]` |

We have tools for [ini](https://github.com/btrepp/game-mods/tree/main/dist/mods/ini) and
[JSON](https://github.com/btrepp/game-mods/tree/main/dist/mods/json) files. For another kind, look for one or
[make it](../packages/tool.md).

Any mod or set can then set values in them, with `[values.<name>.<file>]`. For an ini file, sections go after that:

```toml
[values.loader.config.Logging]
Enabled = false
Level = "Warning"

[values.game.engine."/Script/Engine.Engine"]
bSmoothFrameRate = "True"
```

- `<name>` is from `[requires]`, or `game` for the package that `game` names, or `self`.
- `<file>` is the name that package gave the file.
- What's in there is up to the tool. It [says what it takes](../packages/tool.md#saying-what-it-takes).
- Names with a `.` or `/` need quotes.
- If the file doesn't exist, modset makes it.

See [who wins](../sets/settings.md) if several packages set the same thing.
