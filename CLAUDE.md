# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), published
for others. See [docs/layout.md](docs/layout.md).

## Directory structure

```
src/mods/<game>-<what>/  → a mod, named for what it does
                           (e.g. pragmata-suppress-mouse-switch): modset.toml (game,
                           requirements, files), README.md (use),
                           FINDINGS.md (how the game works where the mod hooks
                           in), install.sh, mod files
src/mods/<loader>/       → someone else's mod loader: only a modset.toml that points at
                           the official download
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
  community layouts): install scripts download pinned, checksum-verified releases.
- Every mod has a modset.toml (format: src/apps/modset/README.md), in this order: description,
  game, settings-file, by-hand, requires, platform, settings. A game is its own package, with only
  description and `[game]`; mods name it as `game`. Each platform is one
  block, without sub-headings: `launch.…`, `source.…`, then `files.…` lines.
  Use `[platform.any]` for what isn't tied to a build of the game.
- FINDINGS.md says which game build it was worked out on. That's a note, not something to keep
  current. While there's an install.sh, it has the tested build too: it refuses others without
  --force if the mod hooks or patches the game, and only warns for a config mod.
- An input mod must work with a stock Steam Input template (e.g. Gamepad +
  Gyro → Mouse): no custom layout required.

## Toolchain

`nix develop` (or direnv) gives cargo/rustc/clippy, zig, binutils, python+pefile,
shellcheck. Rust apps follow the house rules of ~/Code/game-toolkit (functional
style, free functions, small files, parse-don't-validate, effects at the edges) and
its lint wall, which is in the workspace Cargo.toml.
Each mod and app has a `default.nix`; the root flake exposes them as packages:
`nix build .#<mod>` (mod folder, deps pinned in vendor/), `.#tdb-dump`, `.#dist`
(release files, without vendor/). A new mod = a folder with a `default.nix`; the flake finds it.

## Git commits

Conventional commits: `type(scope): description`, with the mod or app as the
scope, e.g. `fix(pragmata-suppress-mouse-switch): ...`, `feat(re-engine): ...`.
