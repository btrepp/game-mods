# modset

Makes a game's folder match a list of mods, with files that work like Cargo's. Working name,
first version, tested only on Linux.

For a computer without nix, `nix build .#modset-static` makes one file that runs on any x86-64
Linux, SteamOS included. `.#modset-windows` makes a `modset.exe`, which hasn't been run yet.

Each game you mod has its own list, named after the game:

```toml
# ~/.config/modset/games/stage-tour.toml
[dependencies]
"btrepp/stage-tour-random-song" = "0.1"
```

```
nix run .#modset -- plan     # show what would change
nix run .#modset -- apply    # change it
nix run .#modset -- update   # pick newer versions, for the next apply
```

These do every game with a list, or only the ones you name (`apply stage-tour`).

`apply` also installs what the mod depends on. To remove a mod, and anything only it needed,
delete its line or write `{ version = "0.1", enabled = false }`, then apply. An empty list removes everything modset added;
a deleted one doesn't.

- `stage-tour.lock`, next to the list, holds the exact versions and checksums, so the same list
  installs the same files until you `update`.
- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- Settings files a package brings are written only if missing.
- Packages are data: nothing in one runs at install time.

## Settings

Values to keep set in ini-style files, by file and section:

```toml
[settings."BepInEx/config/BepInEx.cfg".Logging]
UnityLogListening = false
```

`plan` shows any that have drifted, and `apply` sets them again. Everything else in the file is
left alone. Dropping one from the list leaves its value as it is.

## Launch options

If the mods need a Steam launch option, `apply` sets it and clears it again when they're gone. It
never replaces one you set yourself: to combine them, put the result in the list.

```toml
[game]
launch = "mangohud ./run_bepinex.sh %command%"
```

This asks the running Steam through its debug interface, which is off until you create
`~/.local/share/Steam/.cef-enable-remote-debugging` and restart Steam. While it's on, any program
on the computer can control Steam. Without it, modset prints the option for you to set.

## Packages

```toml
# modset.toml
[package]
name = "btrepp/stage-tour-random-song"
version = "0.1.0"
description = "One button in the song list jumps to a random song."
game = "stage-tour"

[dependencies]
"bepinex/il2cpp-linux" = "6.0.0-be.793"

[files] # path in the package = path in the game folder
"RandomSong.dll" = "BepInEx/plugins/stage-tour-random-song/RandomSong.dll"
```

Versions mean what they do in Cargo, except that a game gets one version of each package: the
newest that suits every mod needing it. A mod loader has no `game`, since it works in
several. `[install]` (`needs`, `executable`, `launch`) and `[defaults]` are optional; see
`index/packages/bepinex`. modset itself knows no games or loaders.

To publish a version, put its `modset.toml` in the index as
`index/packages/<owner>/<name>/<version>.toml`, with a `[source]`: `url` (a zip), `sha256`, and
`root` if the package is in a folder in the zip. Don't change it afterwards.

`index/games/<name>.toml` has a game's Steam app ID; Steam's own files say where it's installed.

To use another index, put `index = "…"` in `~/.config/modset/config.toml`: an https link to a zip
with an `index` folder, or the absolute path of an index folder.

## Patches

Use a folder instead of what the index says, for that game:

```toml
[game] # a copy from another store
path = "/home/me/Games/STAGE TOUR"

[patch] # a mod in development; its folder needs a modset.toml
"btrepp/stage-tour-random-song" = { path = "/path/to/game-mods/result" }
```

A patched package needn't be in the index. Before changing `[game]`, apply with an empty list, or
the old folder keeps its files.

## Not there yet

Settings in files that aren't ini-style, and finding games from stores other than Steam.
