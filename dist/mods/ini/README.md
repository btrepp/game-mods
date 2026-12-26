# ini

A [tool](https://btrepp.github.io/game-mods/packages/tool.html) that sets values in ini files. A package that has such a
file names it as the file's tool:

```toml
[requires]
ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

[settings.config]
path = "SomeMod/config.ini"
tool = "ini"
```

Mods and sets then [set values](https://btrepp.github.io/game-mods/format/settings.html) in it. In an ini file, those
are `key = value` lines in a `[section]`:

```toml
[values.some-mod.config.Display]
Size = 3
Title = "Hello"
FullScreen = "True" # true would be written without a capital

[values.some-mod.config]
top = 1 # above the first section
```

- Put a section's name in quotes if it has a `.` or a `/`.
- If a key is in there several times, only the first one changes. It can't set lists, like Unreal's `+Paths=`.
- The rest of the file stays as it is. It has to be UTF-8.
