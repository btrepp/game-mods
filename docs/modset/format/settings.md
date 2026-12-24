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

A loader has its own files, and a game's package has the game's.

Any mod or set can then set values in them, without knowing where they are.
`[values.<name>.<file>.<section>]` has the keys for one section:

```toml
[values.loader.config.Logging]
Enabled = false
Level = "Warning"

[values.game.engine."/Script/Engine.Engine"]
bSmoothFrameRate = "True"
```

- `<name>` is from `[requires]`, or `game` for the package that `game` names, or `self`.
- `<file>` is the name that package gave the file.
- For keys that are before any section in the file, or in a file without them, put them straight in
  `[values.<name>.<file>]`.
- JSON can have names in names, so there can be more after the file's name, like
  `[values.game.modlist.modStatus.SomeMod]`. An ini file only has sections. Values in a JSON list can't be
  set.
- Names with a `.` or `/` need quotes.
- Values are text, numbers or `true` and `false`. An ini file gets them as they are here, so use
  text like `"True"` if the game wants a capital.
- If the file isn't there, modset makes it. It has to be UTF-8 text.

See [who wins](../sets/settings.md) if several packages set the same thing.
