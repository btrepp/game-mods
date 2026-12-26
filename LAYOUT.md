# Layout

```
src/mods/<mod>/          a mod that is only text, like Lua, settings or a list of others; or what we build one from
src/games/<game>/        what mods need to know about a game: only a game.toml
src/apps/<app>/          modset, and what helps to make mods or tools
dist/mods/<mod>/         a mod that points at a download, from others or built here
dist/                    how it's all released
docs/                    modset's docs, and steam-input-layouts.md, on writing those
```

A mod for one game is named `<game>-<what it does>`. One with a `source` in its `modset.toml` is in
`dist/mods`, and any other is all in `src/mods`.

`src/` and `dist/` are flat, not grouped by engine or platform. [Tags](docs/modset/format/keys.md) do that.

## A mod

| File | Is |
|---|---|
| `modset.toml` | what it is, its game, what it needs and what goes where. [Format](docs/modset/format/README.md) |
| `modset.lock` | the exact versions it was made with, if it needs others |
| `README.md` | how to use it |
| `FINDINGS.md` | how the game works where the mod hooks in, and which build that was worked out on |
| `default.nix` | how to build it, if there's something to build |
| `steam-input.toml` | the game's actions in Steam, for [steam-input-layout](src/apps/steam-input-layout/) |

## dist

- `default.nix` makes a zip for each mod that has something to build, and `modset.nix` makes modset's downloads.
- `addresses.nix` knows each package's address.
- `releases.nix` names each release after a hash of its files, so only what changed is released.
- `update-mods.py` points mods at the newest version of what they download. GitHub runs it each week for other people's, and
  after each release for ours.
- `lock-mods.py` writes the [`modset.lock`](docs/modset/format/lock.md#in-a-mod) of the mods here, and commits them. GitHub
  runs it after that, so that updates reach the mods on top.

## docs

- `modset/` is modset's docs. `modset.nix` makes them a website.
- `catalogue.nix` fills in the [catalogue](https://btrepp.github.io/game-mods/catalogue/), which is
  `src/apps/catalogue`, from every `modset.toml` and `game.toml`.
