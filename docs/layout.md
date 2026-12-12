# Repository layout

Split by **what a directory's output is**, following the same idea as `src/` in the
world monorepo: `src/` says how to build or install a thing, and holds no
environment-specific config.

`src/` is flat: one folder per game fix or tool, as siblings.

- A **fix** (has `mod.json`) is one game. It's self-contained: a user should only need that folder.
  `install.sh` finds the game in any Steam library, downloads pinned dependencies, and
  supports `--uninstall` (or an equivalent undo).
- A **tool** (no `mod.json`) is used to *find* a fix (type dumps, disassembly helpers, mod
  loaders' probes). Tools are shared across fixes, so they never name a game.
- `steam-input/*`: our Steam Input layouts, kept for history. They're deliberately separate
  from the mods: a mod must work with the stock Gamepad template plus Gyro → Mouse, and
  layouts are personal taste, shared through Steam's community layouts if anywhere.
- `dist/`: how fixes are distributed. It builds the release zips from the mod packages,
  leaving out `vendor/`, because install.sh downloads its pinned dependencies itself and
  the zips should only redistribute our own files.

Flat within each folder: no grouping by engine or platform. Engine-specific tools say
so in their name (`re-engine`, `ue4ss`).

Each mod and tool has a `default.nix` (its package); the root `flake.nix` only wires them
up. A Steam Workshop item would also belong under `dist/`.
