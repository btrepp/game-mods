# Overrides

`[override]` in your set changes how a package is installed, even one that another mod brought in. It
goes by [address](../format/addresses.md), not short name:

```toml
[override]
"git+https://github.com/someone/their-mod" = { from = "git+https://github.com/me/their-mod" }
```

Only the set you apply can override. modset ignores an `[override]` in a modpack or a set inside yours.

## More

- [A mirror or a fork](mirror-or-fork.md)
- [A folder on your computer](folder.md)
- [Another build of the game](another-build.md)
- [Two mods with the same file](same-files.md)
- [Something you installed yourself](installed-yourself.md)
- [Leaving something out](off.md)
- [Which game](which-game.md)
- [A game outside Steam](outside-steam.md)
