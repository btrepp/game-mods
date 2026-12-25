# Hacking

[LAYOUT.md](LAYOUT.md) is where everything is, and [PRINCIPLES.md](PRINCIPLES.md) is what to go by.

## Building

You need [Nix](https://nixos.org/download/) with flakes, on Linux. It brings everything else.

| Command | Makes |
|---|---|
| `nix develop` | a shell with the tools: cargo, clippy, zig, binutils, python, shellcheck |
| `nix build .#<mod>` | one mod |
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
- Name every file that goes next to the game's program, so that the `INSTALL.md` can say which DLLs Proton
  needs.
- Don't commit other people's files. Point at their download, with a checksum.
- Don't commit anything personal: no host names, IP addresses, controller serials or Steam account IDs.
- An input mod has to work with one of Steam's own templates, like Gamepad with Gyro to Mouse.

## Trying newer versions

GitHub updates the loaders each week, but the mods for a game keep the versions in their `modset.lock`. To move one on:

1. Try the game with the new loader, with [`at = "newest"`](docs/modset/sets/updating.md#one-mods-version) for it in your set.
2. If it works, run `python3 dist/lock-mods.py MOD...` with the mods for that game, and push the commits it makes.
   Don't rebase or squash them, as the locks have their hashes.

Do the second after changing any mod that others here require, too.

## Releasing

Pushing to `main` releases whatever changed and updates the website. There are no version numbers to change.

## Commits

`type(scope): description`, with the mod or app as the scope, like
`fix(pragmata-suppress-mouse-switch): …`.
