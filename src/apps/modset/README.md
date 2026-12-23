# modset

Makes a Steam game's folder match a list of mods. Working name, first version, tested only
on Linux.

```toml
# ~/.config/modset/mods.toml
[games.4452700] # STAGE TOUR's Steam app ID
"btrepp/stage-tour-random-song" = true
```

```
nix run .#modset -- plan    # show what would change
nix run .#modset -- apply   # change it
```

`apply` also installs whatever the mod requires. Set a mod to `false` and apply again to
remove it, and anything only it needed. Keep the game's section, or modset won't look at it.
If the mods need a Steam launch option, it's printed for you to set.

- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- Settings files are written only if missing.
- Downloads are checked against the index's checksum. Packages are data: nothing in one runs
  at install time.

## Packages

A package is `owner/name`, described by `index/<owner>/<name>.toml` in this repo (see the ones
there). It can require any other package. modset knows no games or mod loaders: a recipe says
which app it's for and where each file goes. `index = "…"` at the top of `mods.toml` uses
another index: an https URL or an absolute path.

## Developing a mod

Point a name at a local folder with a `modset.toml` (a recipe without `[archive]`). It's used
wherever that package is wanted, including as a dependency, and needn't be in the index:

```toml
[overrides]
"btrepp/stage-tour-random-song" = "/path/to/game-mods/result"
```

## Not there yet

Mod options, several versions of one package, and a lock file: you get what the index says now.
