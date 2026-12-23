# Repository layout

Split by **what a directory's output is**, following the same idea as `src/` in the
world monorepo: `src/` says how to build or install a thing, and holds no
environment-specific config.

`src/` is cut by **what the thing produces**, like world's `src/apps` vs `src/libs`, and
flat inside each folder (no grouping by engine or platform):

- `src/mods/*`: one mod per folder, named `<game>-<what it does>` and identified by its
  `mod.json`. It's self-contained: a user should only need that folder. `install.sh` finds the game in any
  Steam library, checks the build against `mod.json`, downloads pinned dependencies, and
  supports an undo.
- `src/apps/*`: things you build or run to *make* a mod (type-dump plugin, disassembler,
  mod-loader probe). As in world, an app produces something runnable. Apps are shared
  across mods, so they never name a game.
- `index/`: what modset (`src/apps/modset`) can install. `packages/<owner>/<name>/<version>.toml`
  is that version's `modset.toml` plus a `[source]` (download link and checksum);
  `games/<name>.toml` says which stores a game is in.
- `dist/`: how mods are distributed. It builds the release zips from the mod packages,
  leaving out `vendor/`, because install.sh downloads its pinned dependencies itself and
  the zips should only redistribute our own files.

Each mod and app has a `default.nix` (its package); the root `flake.nix` only wires them
up. A Steam Workshop item would also belong under `dist/`.
