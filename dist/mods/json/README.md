# json

A [tool](https://btrepp.github.io/game-mods/packages/tool.html) that sets values in JSON files. A package that has such a
file names it as the file's tool:

```toml
[requires]
json = "git+https://github.com/btrepp/game-mods#dist/mods/json"

[settings.config]
path = "SomeMod/config.json"
tool = "json"
```

Mods and sets then [set values](https://btrepp.github.io/game-mods/format/settings.html) in it, as deep as it goes:

```toml
[values.some-mod.config.display]
size = 3

[values.some-mod.config.display.colours]
text = "#ffffff"
```

- Values are text, numbers, `true` or `false`. It can't change lists, or replace a whole group.
- The rest of the file stays as it is, down to the spaces. It has to be UTF-8.
