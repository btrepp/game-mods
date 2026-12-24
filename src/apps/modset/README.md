# modset

Makes a game's folder match a set of mods: it downloads them and whatever they require, changes the
settings they need, and can take it all out again. It's one program for Linux, Windows and macOS.
Working name, first version.

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

The documentation is in [docs/modset](../../../docs/modset/README.md):

- [Install it, and all the commands](../../../docs/modset/README.md)
- [Sets](../../../docs/modset/sets.md): switching, modpacks, settings, overrides, uninstalling
- [Making a package](../../../docs/modset/packages.md)
- [Format reference](../../../docs/modset/format.md) for `modset.toml` and sets
- [Catalogue](../../../docs/modset/catalogue.md) of the mods and games here
- [Is it safe?](../../../docs/modset/README.md#is-it-safe) and
  [what it can't do yet](../../../docs/modset/README.md#not-there-yet)

## Status

- **Linux:** it has installed and updated the MechWarrior 5: Clans mods in the real game. The other
  mods have only been installed in stand-in game folders.
- **Windows:** it's only had automatic tests, and a release doesn't wait for those.
- **macOS:** it's built, but not tested.

## Building it

`nix build .#modset` from the top of the repo, or `cargo build -p modset`. Tests are
`cargo test -p modset`.
