# Updating modset

```
modset self-update
```

This replaces modset with the newest one, after checking that it runs. Your sets and games stay as they are. It never
updates by itself. If you installed it with nix, use that to update it.

## Another channel

A channel is where new versions come from. To use somebody else's, or your own, put it in `config.toml`, next to your
[`sets` folder](../sets/README.md#where-sets-are):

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
