# Repository layout

Split by **what a directory's output is**, following the same idea as `src/` in the
world monorepo: `src/` says how to build or install a thing, and holds no
environment-specific config.

`src/` is cut by **what the thing produces**, like world's `src/apps` vs `src/libs`, and
flat inside each folder (no grouping by engine or platform):

- `src/mods/*`: one package per folder. Our mods are named `<game>-<what it does>`. Other people's
  mod loaders, which our mods require, go by their own names and are only a `modset.toml` that
  points at the official download. A mod has:
  - `modset.toml`: what it is, the game and build it was tested on, what it requires and what
    it installs. [modset](../src/apps/modset/README.md) reads it.
  - `default.nix` builds it, `README.md` is how to use it, and `FINDINGS.md` is how the game
    works where the mod hooks in.
  - `install.sh` installs it without modset: finds the game in any Steam library, checks the
    build against `modset.toml`, downloads pinned dependencies, and supports an undo. It goes
    once modset has been shown to install that mod in the real game.
- `src/apps/*`: things you build or run to *make* a mod (type-dump plugin, disassembler,
  mod-loader probe). As in world, an app produces something runnable. Apps are shared
  across mods, so they never name a game.
- `dist/`: how mods are distributed. It builds the release zips from the mod packages,
  leaving out `vendor/`, because install.sh downloads its pinned dependencies itself and
  the zips should only redistribute our own files.

Each mod and app has a `default.nix` (its package); the root `flake.nix` only wires them
up. A Steam Workshop item would also belong under `dist/`.
