# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), published
for others. See [docs/layout.md](docs/layout.md).

## Directory structure

```
src/mods/<game>-<what>/  → a mod, named for what it does
                           (e.g. pragmata-suppress-mouse-switch): modset.toml (game,
                           tested build, requirements, files), README.md (use),
                           FINDINGS.md (how the game works where the mod hooks
                           in), install.sh, mod files
src/loaders/<loader>/    → someone else's mod loader as a modset.toml that points at
                           the official download
src/apps/<app>/          → reverse-engineering helpers; never name a game
dist/                    → how mods are distributed (release zips)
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
- Every mod has a modset.toml (format: src/apps/modset/README.md). After verifying a new game
  build, update `tested-steam-build` in the same commit as any fix. install.sh refuses other
  builds without --force if the mod hooks or patches the game, and only warns for a config mod.
- An input mod must work with a stock Steam Input template (e.g. Gamepad +
  Gyro → Mouse): no custom layout required.

## Toolchain

`nix develop` (or direnv) gives cargo/rustc/clippy, zig, binutils, python+pefile,
shellcheck. Rust apps follow the house rules of ~/Code/game-toolkit (functional
style, free functions, small files, parse-don't-validate, effects at the edges) and
its lint wall, which is in the workspace Cargo.toml.
Each mod and app has a `default.nix`; the root flake exposes them as packages:
`nix build .#<mod>` (mod folder, deps pinned in vendor/), `.#tdb-dump`, `.#dist`
(release zips, without vendor/). A new mod = a `default.nix` + one line in flake.nix.

## Git commits

Conventional commits: `type(scope): description`, with the mod or app as the
scope, e.g. `fix(pragmata-suppress-mouse-switch): ...`, `feat(re-engine): ...`.
