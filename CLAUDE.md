# game-input-fixes

Fixes that make PC games work with a controller plus Steam Input gyro → mouse,
published for others. See [docs/layout.md](docs/layout.md).

## Directory structure

```
src/mods/<game>/         → game-side fix: mod.json (app id, kind, tested build
                           range), README.md (use), FINDINGS.md (how the game
                           decides input mode), install.sh, mod files
src/steam-input/<game>/  → our Steam Input layouts: versioned, never packaged
src/apps/<app>/          → reverse-engineering helpers; never name a game
dist/                    → how fixes are distributed (release zips)
docs/                    → repo-wide docs
```

Cut by what the thing produces (like world's src/apps vs src/libs); flat inside
each folder. One game can appear in both mods/ and steam-input/.

Rules:
- Nothing personal or device-specific: no hostnames, IPs, controller serials, or
  Steam IDs. Which device has what installed is private state and lives elsewhere.
- Don't commit third-party binaries or other people's work (REFramework, UE4SS,
  community layouts): install scripts download pinned, checksum-verified releases.
- Every mod has a mod.json: `steam_appid`, `kind` ("code" hooks/patches the game and
  install refuses untested builds without --force; "config" only warns), and
  `builds.min/max` (Steam buildids it was tested on). After verifying a new game
  build, widen `max` in the same commit as any fix.
- Mods stay independent of Steam Input layouts: they must work with the plain
  Gamepad template + Gyro → Mouse.

## Toolchain

`nix develop` (or direnv) gives zig, binutils, python+pefile, shellcheck.
Each mod and app has a `default.nix`; the root flake exposes them as packages:
`nix build .#pragmata` (mod folder, deps pinned in vendor/), `.#tdb-dump`, `.#dist`
(release zips, without vendor/). A new mod = a `default.nix` + one line in flake.nix.

## Git commits

Conventional commits: `type(scope): description`, with the mod or app as the
scope, e.g. `fix(pragmata): ...`, `feat(re-engine): ...`.
