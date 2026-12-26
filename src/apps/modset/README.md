# modset

A command-line mod manager. It downloads the mods in a set and what they require, changes the settings
they need, and can undo all of it. It's made for Linux, and there are Windows and macOS versions too.

```
modset add stage-tour git+https://github.com/btrepp/game-mods#dist/mods/stage-tour-random-song
modset apply stage-tour
```

The documentation is in [docs/modset](../../../docs/modset/README.md):

- [Install it](../../../docs/modset/start/install.md), and [all the commands](../../../docs/modset/start/commands.md)
- [Sets](../../../docs/modset/sets/README.md): switching, modpacks, settings, uninstalling
- [Overrides](../../../docs/modset/overrides/README.md)
- [Making a package](../../../docs/modset/packages/README.md)
- [Format reference](../../../docs/modset/format/README.md) for `modset.toml` and sets
- [Catalogue](https://btrepp.github.io/game-mods/catalogue/) of the mods and games here
- [Is it safe?](../../../docs/modset/start/safety.md) and
  [what it can't do yet](../../../docs/modset/start/limits.md)

## Building it

`nix build .#modset` from the top of the repo, or `cargo build -p modset`. Tests are
`cargo test -p modset`.
