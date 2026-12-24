# Repository layout

Split by **what a directory's output is**, following the same idea as `src/` in the
world monorepo: `src/` says how to build or install a thing, and holds no
environment-specific config.

`src/` is cut by **what the thing produces**, like world's `src/apps` vs `src/libs`, and
flat inside each folder (no grouping by engine or platform):

- `src/mods/*`: one package per folder. Our mods are named `<game>-<what it does>`. Other people's
  mod loaders, which our mods require, go by their own names and are only a `modset.toml` that
  points at the official download. A mod has:
  - `modset.toml`: what it is, which game it's for, what it requires and what it
    installs. [modset](../src/apps/modset/README.md) reads it.
  - `README.md` is how to use it, and `FINDINGS.md` is how the game works where the mod hooks in.
    `default.nix` builds it, if there's anything to build.
  - `INSTALL.md`, the same steps by hand for people without modset. `dist/by-hand.nix` makes it from
    `modset.toml`. There are no install scripts. mw5-mercs-vr, which modset can't install yet, has no
    `modset.toml` and its own `INSTALL.md`.
- `src/games/*`: one package per game, with only a `game.toml` that says its Steam ID and such.
- `src/apps/*`: things you build or run to *make* a mod (type-dump plugin, disassembler,
  mod-loader probe). As in world, an app produces something runnable. Apps are shared
  across mods, so they never name a game.
- `dist/`: how mods are distributed. It builds a release zip from each mod that has files. The
  rest (loaders, games) are only a `modset.toml` or `game.toml`, which modset reads from this repo, so a push to `main` is
  enough. `dist/addresses.nix` knows which is which. The zips only have our own files. `dist/modset.nix` does the same for modset.
  `dist/releases.nix` works out each release's tag, which is a hash, for the release job and the
  docs.
- `docs/modset/`: modset's docs. `nix build .#docs` makes them a website, with the catalogue
  (`src/apps/catalogue`) next to it and exact download links; the release job puts it on GitHub Pages.

Each app has a `default.nix` (its package); the root `flake.nix` only wires them
up, and finds mods by their folder. A Steam Workshop item would also belong under `dist/`.
