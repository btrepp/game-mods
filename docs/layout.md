# Repository layout

Split by **what a directory's output is**, following the same idea as `src/` in the
world monorepo: `src/` says how to build or install a thing, and holds no
environment-specific config.

`src/` is cut by **what the thing produces**, like world's `src/apps` vs `src/libs`, and
flat inside each folder (no grouping by engine or platform):

- `src/mods/*`: one package per folder. Our mods are named `<game>-<what it does>`. Other people's
  mod loaders, which our mods require, go by their own names and are only a `modset.toml` that
  points at the official download. Games (`mw5-clans`) are also packages, with only a `modset.toml`
  that says their Steam ID and such. A mod has:
  - `modset.toml`: what it is, which game it's for, what it requires and what it
    installs. [modset](../src/apps/modset/README.md) reads it.
  - `default.nix` builds it, `README.md` is how to use it, and `FINDINGS.md` is how the game
    works where the mod hooks in.
  - `install.sh` installs it without modset: finds the game in any Steam library, checks the
    build against the one it was tested on, downloads pinned dependencies, and supports an undo. It goes
    once modset has been shown to install that mod in the real game.
- `src/apps/*`: things you build or run to *make* a mod (type-dump plugin, disassembler,
  mod-loader probe). As in world, an app produces something runnable. Apps are shared
  across mods, so they never name a game.
- `dist/`: how mods are distributed. It builds a release zip from each mod package (only the
  `modset.toml` for the loaders),
  leaving out `vendor/`, because install.sh downloads its pinned dependencies itself and
  the zips should only redistribute our own files. `dist/modset.nix` does the same for modset.
  `dist/releases.nix` works out each release's tag, which is a hash, for the release job and the
  docs.
- `docs/modset/`: modset's docs. `nix build .#docs` makes them a website, with the catalogue from
  every `modset.toml` and exact download links; the release job puts it on GitHub Pages.

Each mod and app has a `default.nix` (its package); the root `flake.nix` only wires them
up, and finds mods by their folder. A Steam Workshop item would also belong under `dist/`.
