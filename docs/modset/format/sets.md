# What only sets have

A set can have anything a mod can, and `[override]`. That has an entry for each package to change, by its
address:

| Key | Is |
|---|---|
| `from` | another [address](addresses.md) to get it from |
| `path` | a folder with its `modset.toml`, instead of `from` |
| `at` | [which version](../sets/updating.md#one-mods-version): `"newest"`, or a commit with all 40 digits |
| `source` | another link for the archive in its `source.url`. The checksum has to match |
| `external` | `true` if you installed its files yourself |
| `off` | `true` to [leave it out](../overrides/off.md), whoever requires it. Goes with no other key |
| `platform` | which of its [platforms](platforms.md) to use |
| `over` | addresses of packages whose files [its own replace](../overrides/same-files.md) |
| `game-path` | where the game is, if not in Steam. Only for a game's package |

A relative `path` or `game-path` starts from the folder the set is in. These two lines are the same:

```toml
[override]
"git+https://github.com/someone/their-mod" = { external = true }
```

```toml
[override]
"git+https://github.com/someone/their-mod".external = true
```

[Overrides](../overrides/README.md) has examples. `plan` says if one isn't used.
