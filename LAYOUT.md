# Layout

```
src/mods/<game>-<what>/  a mod, named for what it does
src/mods/<loader>/       someone else's mod loader: only a modset.toml that points at its download
src/games/<game>/        what mods need to know about a game: only a game.toml
src/apps/<app>/          modset, and tools for making mods
dist/                    how it's all released
docs/                    modset's docs, and the Steam Input reference
```

`src/` is flat, not grouped by engine or platform. [Tags](docs/modset/format/keys.md) do that.

## A mod

| File | Is |
|---|---|
| `modset.toml` | what it is, its game, what it needs and what goes where. [Format](docs/modset/format/README.md) |
| `README.md` | how to use it |
| `FINDINGS.md` | how the game works where the mod hooks in, and which build that was worked out on |
| `default.nix` | how to build it, if there's something to build |

`mw5-mercs-vr` has an `INSTALL.md` and scripts instead of a `modset.toml`. That's temporary, until modset can do
what it needs.

## dist

- `default.nix` makes a zip of each mod that has files, and `modset.nix` makes modset's downloads.
- `by-hand.nix` writes the `INSTALL.md` in each zip from the `modset.toml`. It's an extra for people without modset,
  so don't write one yourself.
- `addresses.nix` knows each package's address. Those without files of their own aren't released, as modset
  reads them from this repo.
- `releases.nix` names each release after a hash of its files, so only what changed is released.

## docs

- `modset/` is modset's docs. `modset.nix` makes them a website.
- `catalogue.nix` fills in the [catalogue](https://btrepp.github.io/game-mods/catalogue/), which is
  `src/apps/catalogue`, from every `modset.toml` and `game.toml`.
