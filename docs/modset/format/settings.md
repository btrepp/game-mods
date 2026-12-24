# Settings and values

A package says which settings files it has, and gives each a name:

```toml
[settings.engine]
path = "%LOCALAPPDATA%/TheirGame/Saved/Config/Windows/Engine.ini"
format = "ini"
```

| Key | Is |
|---|---|
| `path` | [where it is](paths.md) |
| `format` | `"ini"`, which is `key = value` lines and `[section]` headings, or `"json"` |

Any mod or set can then set values in them, with `[values.<name>.<file>.<section>]`:

```toml
[values.loader.config.Logging]
Enabled = false
Level = "Warning"

[values.game.engine."/Script/Engine.Engine"]
bSmoothFrameRate = "True"
```

- `<name>` is from `[requires]`, or `game` for the package that `game` names, or `self`.
- `<file>` is the name that package gave the file.
- Keys outside any section go in `[values.<name>.<file>]`.
- JSON can go deeper, like `[values.game.modlist.modStatus.SomeMod]`. Values in a JSON list can't be set.
- Names with a `.` or `/` need quotes.
- Values are text, numbers, `true` or `false`. If an ini file needs `True` with a capital, use `"True"`.
- If the file doesn't exist, modset makes it. It has to be UTF-8.

See [who wins](../sets/settings.md) if several packages set the same thing.
