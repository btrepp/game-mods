# game-input-fixes

Fixes that make PC games work with a controller plus Steam Input gyro → mouse,
published for others. See [docs/layout.md](docs/layout.md).

## Directory structure

```
src/mods/<game>/   → one fix per game: README.md (use), FINDINGS.md (how the game
                     decides input mode, with build/version), install.sh, mod files
src/tools/<tool>/  → reusable reverse-engineering tools, no game specifics
dist/              → how fixes are distributed (release zips)
docs/              → repo-wide docs
```

Rules:
- Nothing personal or device-specific: no hostnames, IPs, controller serials, or
  Steam IDs. Which device has what installed is private state and lives elsewhere.
- Don't commit third-party binaries or other people's work (REFramework, UE4SS,
  community layouts): install scripts download pinned, checksum-verified releases.
- Every mod's FINDINGS.md names the game build it was reverse-engineered on.

## Toolchain

`nix develop` (or direnv) gives zig, binutils, python+pefile, shellcheck.
Each mod and tool has a `default.nix`; the root flake exposes them as packages:
`nix build .#pragmata` (mod folder, deps pinned in vendor/), `.#tdb-dump`, `.#dist`
(release zips, without vendor/). A new mod = a `default.nix` + one line in flake.nix.

## Git commits

Conventional commits: `type(scope): description`, with the mod or tool as the
scope, e.g. `fix(pragmata): ...`, `feat(re-engine): ...`.
