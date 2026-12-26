# Hacking

[LAYOUT.md](LAYOUT.md) is where everything is, and [PRINCIPLES.md](PRINCIPLES.md) is what to go by.

## Building

You need [Nix](https://nixos.org/download/) with flakes, on Linux. It brings everything else.

| Command | Makes |
|---|---|
| `nix develop` | a shell with the tools: cargo, clippy, zig, binutils, python, shellcheck |
| `nix build .#<mod>` | one mod that has something to build, as a folder to [try](docs/modset/packages/try-it.md) |
| `nix build .#modset` | modset, after running its tests |
| `nix build .#docs` | the website, in `result/` |
| `nix build .#dist` | the zips that get released |

Nix only sees files that git knows about, so `git add` new ones first.

For the Rust apps, run these in `nix develop` before you commit:

```
cargo fmt
cargo clippy --all-targets
cargo test
```

Tools like `src/mods/ini`, and `src/apps/modset-tool` that they use, are projects of their own, so run them there too.

Clippy is strict here. [PRINCIPLES.md](PRINCIPLES.md#code) says why.

## Adding a mod

1. Make `src/mods/<game>-<what it does>/` with a `modset.toml` and a `README.md`.
   [Making a package](docs/modset/packages/README.md) explains the first.
2. If the game isn't in `src/games/` yet, add `src/games/<game>/game.toml`.
3. [Try it](docs/modset/packages/try-it.md) from your folder.

There's nothing to register: the flake, the catalogue and the releases find it by its folder.

- Give it [tags](docs/modset/format/keys.md), like `controller`, `steam-input` or `quality-of-life`. One for an
  engine has that: `unreal`, `re-engine` or `unity-il2cpp`.
- Keep the `modset.toml` in this order: description, tags, game, tool, in, args, with, requires, platform, settings, values. Each
  platform is one block: `launch.…`, `source.…`, then `files.…`. Edits come after it.
- Don't commit other people's files. Point at their download, with a checksum.
- Don't commit anything personal: no host names, IP addresses, controller serials or Steam account IDs.
- For Steam Input, [steam-input-layout](src/apps/steam-input-layout/README.md#a-new-game) makes the long files.
- An input mod has to work with one of Steam's own templates, like Gamepad with Gyro to Mouse.

## What goes in a mod, and what it requires

- **Without anything to compile**, like Lua, settings or a layout, a mod is only its folder in git. Players get it as it is.
- **If any of it has to be built**, it has a `default.nix`, and gets one zip with all of its files. Code that several share
  is a library in `src/apps`, like steam-input-bridge. Nix builds it into each, and players never see it.
- **It's a mod of its own if it's useful by itself**, like a tool, or a loader that people can use for their own game.

A mod requires what it doesn't work without. That's why ours require the loader, even though it's the loader that runs them.
A loader's files never go in our zips. So a new loader only changes the `modset.lock` of the mods on top, and nothing of
ours has to be built or downloaded again.

## Versions of each other

Mods here have others at the versions in their `modset.lock`. Each week, GitHub gets the newest loaders and then moves
every lock on, so changes reach the mods on top by themselves. To do that right after a change, commit it and run:

```sh
python3 dist/update-mods.py built   # if a mod has something to build: use the new zip
python3 dist/lock-mods.py           # then have the others use that mod
```

Both commit what they change. Don't rebase or squash those, as each lock has the hash of the commits before.
A push stops if a mod doesn't use what's built from it.

Nobody tries every game with every version. If one breaks, [another version](docs/modset/sets/updating.md#one-mods-version)
in a set finds which one did it: every step is a commit of its own.

## Releasing

Pushing to `main` releases the zips that changed and updates the website. modset reads the rest from `main` itself. There are no version numbers to change.

## Commits

`type(scope): description`, with the mod or app as the scope, like
`fix(pragmata-suppress-mouse-switch): …`.
