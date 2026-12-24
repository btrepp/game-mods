# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), published
for others. See [docs/layout.md](docs/layout.md).

## Directory structure

```
src/mods/<game>-<what>/  → a mod, named for what it does
                           (e.g. pragmata-suppress-mouse-switch): modset.toml (game,
                           requirements, files), README.md (use),
                           FINDINGS.md (how the game works where the mod hooks
                           in), mod files. No install scripts: modset
                           installs it, and dist/by-hand.nix writes the steps
                           to do it by hand. mw5-mercs-vr has no modset.toml, as
                           modset can't do what it needs yet
src/mods/<loader>/       → someone else's mod loader, which is a mod too: only a modset.toml
                           that points at the official download
src/games/<game>/        → what mods need to know about a game: only a game.toml
src/apps/<app>/          → reverse-engineering helpers; never name a game
dist/                    → how mods are distributed (release files)
docs/                    → repo-wide docs (steam-input-layouts.md: the layout
                           format; tag every fact verified/seen/exists/unverified)
```

Cut by what the thing produces (like world's src/apps vs src/libs); flat inside
each folder.

Rules:
- Nothing personal or device-specific: no hostnames, IPs, controller serials, or
  Steam IDs. Which device has what installed is private state and lives elsewhere.
- Don't commit third-party binaries or other people's work (REFramework, UE4SS,
  community layouts): modset.toml points at pinned, checksum-verified releases.
- Every mod that modset can install has a modset.toml (format: docs/modset/format/), in this order: description,
  tags, game, requires, platform, settings, values. A game is its own package, with only a game.toml;
  mods name it as `game`. Each platform is one
  block, without sub-headings: `launch.…`, `source.…`, then `files.…` lines.
  Use `[platform.any]` for files that aren't tied to a build of the game, and leave it out if there's
  nothing to install.
- FINDINGS.md says which game build it was worked out on. That's a note, not something to keep
  current.
- An input mod must work with a stock Steam Input template (e.g. Gamepad +
  Gyro → Mouse): no custom layout required.

## Toolchain

`nix develop` (or direnv) gives cargo/rustc/clippy, zig, binutils, python+pefile,
shellcheck. Rust apps follow the house rules of ~/Code/game-toolkit (functional
style, free functions, small files, parse-don't-validate, effects at the edges) and
its lint wall, which is in the workspace Cargo.toml.
The root flake exposes each mod and app as a package: `nix build .#<mod>` (with its INSTALL.md),
`.#tdb-dump`, `.#dist` (release files), `.#docs` (the site). A new mod = a folder with a
`modset.toml`; the flake finds it. If it has files, it's released, as `github:btrepp/game-mods#<mod>`.
If not, modset reads it from `main`: `git+https://github.com/btrepp/game-mods#src/mods/<mod>`. It names every file that goes next to the game's program, so that
the INSTALL.md can say which DLLs Proton needs. It only needs a `default.nix` if something has to be built.

## Git commits

Conventional commits: `type(scope): description`, with the mod or app as the
scope, e.g. `fix(pragmata-suppress-mouse-switch): ...`, `feat(re-engine): ...`.
