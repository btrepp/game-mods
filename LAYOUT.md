# Layout

```
src/mods/<game>-<what>/  a mod, named for what it does
src/mods/<mod>/          a mod for any game, often someone else's: only a modset.toml that points at its download
src/mods/<tool>/         a tool that edits files for mods
src/games/<game>/        what mods need to know about a game: only a game.toml
src/apps/<app>/          modset, and what helps to make mods or tools
dist/                    how it's all released
docs/                    modset's docs, and steam-input-layouts.md, on writing those
```

`src/` is flat, not grouped by engine or platform. [Tags](docs/modset/format/keys.md) do that.

## A mod

| File | Is |
|---|---|
| `modset.toml` | what it is, its game, what it needs and what goes where. [Format](docs/modset/format/README.md) |
| `modset.lock` | the exact versions it was made with, if it needs others |
| `README.md` | how to use it |
| `FINDINGS.md` | how the game works where the mod hooks in, and which build that was worked out on |
| `default.nix` | how to build it, if there's something to build |

## dist

- `default.nix` makes a zip of each mod or tool that has files, and `modset.nix` makes modset's downloads.
- `by-hand.nix` writes the `INSTALL.md` in each zip from the `modset.toml`. It's an extra for people without modset,
  so don't write one yourself.
- `addresses.nix` knows each package's address. Those without files of their own aren't released, as modset
  reads them from this repo.
- `releases.nix` names each release after a hash of its files, so only what changed is released.
- `update-mods.py` points mods at the newest version of what they download from others. GitHub runs it each week.
- `lock-mods.py` writes the [`modset.lock`](docs/modset/format/lock.md#in-a-mod) of the mods here, and commits them. GitHub
  runs it after those updates, so that they reach the mods on top.

## docs

- `modset/` is modset's docs. `modset.nix` makes them a website.
- `catalogue.nix` fills in the [catalogue](https://btrepp.github.io/game-mods/catalogue/), which is
  `src/apps/catalogue`, from every `modset.toml` and `game.toml`.
