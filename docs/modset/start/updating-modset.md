# Updating modset

modset updates itself. It looks for a newer version once a day at most, in the background, when you start a game through
it or apply a set. It checks that the new one runs before it replaces the old one.

This only updates modset. Your mods stay as they are until you [update them](../sets/updating.md), or let a set
[do that by itself](../sets/updating.md#by-itself).

If you installed it with nix or a system package, it leaves updates to that.

To update now:

```
modset self-update
```

## Turning it off

Put this in `config.toml`, next to your [`sets` folder](../sets/README.md#where-sets-are):

```toml
auto-update = false
```

## Another channel

A channel is where new versions come from. To use somebody else's, or your own, put it in `config.toml`:

```toml
channel = "github:someone/their-fork"
```

| Channel | Is |
|---|---|
| `github:owner/repo` | the newest release with the download for your computer. The default is `github:btrepp/game-mods` |
| `https://example.com/modset` | a folder on any website. `file:///…` works too |

To make one, use the same file names as [ours](install.md), like `modset-linux-x64.tar.gz`, with the program at the top of
each. You only need the ones for the systems you support.

modset runs what it gets from there, so only use a channel you trust.
