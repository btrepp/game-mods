# What only sets have

A set is a mod in your `sets` folder, usually with only `[requires]`, `[platform.any]`, and
`[values.<name>.<file>]` for the mods in it. It can have a
[`launch.command`](../sets/launch-options.md) in its `[platform.any]` too.

`[override]` has an entry for each package to change, by its address:

| Key | Is |
|---|---|
| `from` | another [address](addresses.md) to get it from |
| `path` | a folder with its `modset.toml`, instead of `from` |
| `source` | another link for the archive in its `source.url`. The checksum has to match |
| `external` | `true` if you installed its files yourself |
| `platform` | which of its [platforms](platforms.md) to use |
| `game-path` | where the game is, if not in Steam. Only for a game's package |

A relative `path` or `game-path` starts from the folder the set is in. These two lines are the same:

```toml
[override]
"github:someone/their-mod" = { external = true }
```

```toml
[override]
"github:someone/their-mod".external = true
```

[Overrides](../overrides/README.md) has an example of each. `plan` says if one isn't used by anything.
