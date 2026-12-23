# modset

Makes a game's folder match a list of mods. Working name, first version, tested only
on Linux.

```toml
# ~/.config/modset/mods.toml
[mods]
"btrepp/stage-tour-random-song" = true
```

```
nix run .#modset -- plan    # show what would change
nix run .#modset -- apply   # change it
```

`apply` also installs whatever the mod requires. Set a mod to `false` and apply again to
remove it, and anything only it needed. Deleting the line does the same.
If the mods need a Steam launch option, it's printed for you to set.

- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- Settings files are written only if missing.
- Downloads are checked against the index's checksum. Packages are data: nothing in one runs
  at install time.

## Packages

A package is `owner/name`, described by `index/<owner>/<name>.toml` in this repo (see the ones
there). It can require other packages, and its game. A mod loader names no game; it goes where
the mods that require it go. modset itself knows no games or loaders.

A game is `game/<name>`, in `index/game/<name>.toml`, which has its Steam app ID. Steam's own
files say where it's installed, and package paths are inside that folder.

`index = "…"` at the top of `mods.toml` uses another index: an https URL or an absolute path.

## Overrides

Replace a game or package with a folder, for everything that needs it:

```toml
[overrides]
"game/stage-tour" = "/home/me/Games/STAGE TOUR" # a copy from another store
"btrepp/stage-tour-random-song" = "/path/to/game-mods/result" # a mod in development
```

A package's folder needs a `modset.toml` (a recipe without `[archive]`), and it needn't be in
the index. To drop a game override, apply with its mods off first, or their files stay there.

## Not there yet

Mod options, several versions of one package, and a lock file: you get what the index says now.
