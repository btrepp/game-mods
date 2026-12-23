# modset

Makes a game's folder match a list of mods. Working name, first version, tested only on Linux.

Each game you mod has its own list, called whatever you like:

```toml
# ~/.config/modset/games/stage-tour.toml
[mods]
"btrepp/game-mods/stage-tour-random-song" = true
```

```
modset plan     # show what would change
modset apply    # change it
modset update   # pick the newest releases, for the next apply
```

These do every game with a list, or only the ones you name (`apply stage-tour`). With nix, run it
as `nix run .#modset -- plan`. For a computer without nix, `nix build .#modset-static` makes one
file that runs on any x86-64 Linux, SteamOS included. `.#modset-windows` makes a `modset.exe`,
which hasn't been run yet.

`apply` also installs what the mods require. To remove a mod, and anything only it needed, set it
to `false` or delete its line, then apply. An empty list removes everything modset added; a
deleted list doesn't.

- `stage-tour.lock`, next to the list, holds exactly what was picked, with checksums, so you get
  the same files until you `update`.
- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- Packages are data: nothing in one runs at install time. The mods themselves still run in the
  game, so only list ones you trust.

## Where packages come from

There's no central list: a package's name is where it is.

| Name | Is |
|---|---|
| `owner/repo` | the newest GitHub release that has a `<repo>.zip` |
| `owner/repo/package` | the newest that has a `<package>.zip`, for repos with several |
| `https://…/any.zip` | that file, wherever it's hosted |
| `file:///…/any.zip` | a file on this computer |

There are no version numbers to choose. A game has one copy of each package, shared by the mods
that require it.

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

## A game from another store

```toml
[game]
path = "/home/me/Games/STAGE TOUR"
```

Before changing it, apply with an empty list, or the old folder keeps its files.

## Making a package

A zip with a `modset.toml`, at the top or in the zip's one folder:

```toml
description = "One button in the song list jumps to a random song."
game = { steam = 4452700 }
requires = ["btrepp/game-mods/bepinex-il2cpp-linux"]

[files] # path in the package = path in the game folder
"RandomSong.dll" = "BepInEx/plugins/stage-tour-random-song/RandomSong.dll"
```

Put it on a GitHub release and it can be installed. A mod loader for several games has no `game`.
To package someone else's download without rehosting it, add a `[source]` with its `url` and
`sha256`; `src/loaders/bepinex-il2cpp-linux` does that, and shows the other options.

While developing, use a folder with a `modset.toml` instead of the download:

```toml
[patch]
"btrepp/game-mods/stage-tour-random-song" = { path = "/path/to/game-mods/result" }
```

## Not there yet

Settings in files that aren't ini-style, finding games from stores other than Steam, and going
back after an update (keep a copy of the `.lock`).
