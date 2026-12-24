# modset

Makes a game's folder match a set of mods. Working name, first version. It has installed and
updated the MechWarrior 5: Clans mods in the real game on Linux; the other mods have only been
installed in stand-in game folders.

To install a mod:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

Call the game whatever you like, but always the same. Each game uses one set of mods at a time.
`add` puts the mod in that set, and starts one if there isn't any; `apply` makes the game match it.

| Command | Does |
|---|---|
| `modset add <game> <mod>` | puts a mod in the set the game uses |
| `modset remove <game> <mod>` | takes it out |
| `modset plan <game>` | shows what `apply` would change |
| `modset apply <game>` | changes it |
| `modset update <game>` | picks the newest releases, for the next `apply` |
| `modset game list` | shows your games, and the set each uses |
| `modset game use <game> <set>` | switches the game to another [set](#sets-and-modpacks) |
| `modset set list` | shows your sets, and what's in them |
| `modset set add <set> <mod>` | puts a mod in a set, and makes the set if need be |
| `modset set remove <set> <mod>` | takes it out |

The first five are short for doing that to the game's active set. Only `apply` touches a game.

To get it, download the newest `modset-…` from the
[releases page](https://github.com/btrepp/game-mods/releases?q=modset&expanded=true). It's one
program, with nothing to install:

| For | File | Your files are in |
|---|---|---|
| Linux, SteamOS included | `modset-linux-x64.tar.gz` | `~/.config/modset/` |
| Windows | `modset-windows-x64.zip` | `%APPDATA%\modset\` |
| macOS, both kinds | `modset-macos.tar.gz` | `~/.config/modset/` |

With nix, `nix run github:btrepp/game-mods#modset -- help` runs it instead. On Windows and macOS
it's had automatic tests, but no real game yet. macOS stops programs it doesn't know from a
browser: allow it with `xattr -d com.apple.quarantine modset`.

`apply` also installs what the mods require, and removes what nothing requires any more. To remove
everything, empty the set and apply. Deleting its files only makes modset forget the game.

- `games/stage-tour.lock` holds exactly what was picked, with checksums, so you get the same files
  until you `update`.
- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- If Steam has updated the game since your last `apply`, `plan` and `apply` say so, in case a mod
  no longer works with it.
- Files that a mod's own `install.sh` or you put there aren't modset's, so it won't remove them.
  Uninstall those first, or [leave them to yourself](#something-you-installed-yourself).
- Packages are data: nothing in one runs at install time. The mods themselves still run in the
  game, so only list ones you trust.

## Sets and modpacks

A set is a file you can also edit yourself:

```toml
# ~/.config/modset/sets/mercs-vr.toml
description = "Mercs in VR."

[requires] # any short name = where it is
input = "github:btrepp/game-mods#mw5-mercs-steam-input"
vr = "github:someone/a-vr-mod"

[settings.vr.Display] # changes that mod's settings
Scale = 1.2
```

It's written like any other [package](#making-a-package), but only has mods and settings for them.
A game's own file says which set it uses:

```toml
# ~/.config/modset/games/mw5-mercs.toml
set = "mercs-vr"
```

After `modset game use`, `apply` removes the mods that only the old set had. Each set remembers
exactly what was picked for it, so switching back gives you the same files. `update` only updates
the set in use.

Because it's a package, a set can go online as a modpack, and be used by its address:
`modset game use mw5-mercs github:someone/their-pack`.

Sets can require other sets, as deep as you like. One of your own is `set:<name>`:

```toml
[requires]
base = "set:mercs-base"
pack = "github:someone/their-pack"
```

If the mods in a set disagree on a setting or a launch command, the set can settle it, and a set
around that one can change it again: whichever is further out wins.

## Where packages come from

There's no central list: a package's name is where it is.

| Name | Is |
|---|---|
| `github:owner/repo` | the newest release that has the package, as `<repo>.zip`, `.7z`, `.tar.gz` or `.toml` |
| `github:owner/repo#package` | the same for `<package>`, in repos with several |
| `https://…` | that archive or `modset.toml`, wherever it's hosted |
| `file:///…` | a file on this computer |
| `set:name` | your own set, in `sets/name.toml` |

There are no version numbers to choose. A game has one copy of each package, shared by the mods
that require it.

## Getting something from elsewhere

The game's file can also have a `[mods]` section, which goes for every set. There you can say where
to get a mod or anything it requires, instead of from its own address:

```toml
[mods]
# a folder with a modset.toml, for developing a mod
"github:btrepp/game-mods#stage-tour-random-song" = { path = "/home/me/game-mods/result" }
# a fork or mirror
"github:someone/their-mod" = { from = "https://my.host/their-mod.zip" }
# a mirror of the download a package points at; its checksum still has to match
"github:btrepp/game-mods#bepinex-il2cpp" = { source = "https://my.host/bepinex.zip" }
```

This also goes for a package that only other mods require, like the last one. Add
`enabled = false` to install it only while one does.

## Which build of the game

Packages can differ by build: a mod loader for a game's Linux build is a different download from
the one for Windows. modset looks at the game's program to see which it is, so a Windows game on
Proton gets the Windows files. To use another, say so. This works for required packages too:

```toml
[mods]
"github:btrepp/game-mods#bepinex-il2cpp" = { platform = "windows-x64", enabled = false }
```

## Something you installed yourself

If you already have a mod, or a loader that mods require, say so in the game's file instead of
installing it twice. This also works for ones it can't install itself:

```toml
[mods]
"github:btrepp/game-mods#ue4ss" = { external = true }
```

Its files are then yours to install, update and remove. modset only warns if some seem to be
missing. It still handles the rest: settings, launch options and whatever else the mod requires.
If modset had installed it before, it removes its own copy first, so apply before installing yours.

## Which game

Mods name their game's package, which knows its Steam ID and where its program is. All the mods in
a set have to name the same one. You can override it at the top of the game's file, such as for a
copy that isn't Steam's:

```toml
game.path = "/home/me/Games/STAGE TOUR"
```

`game.steam` and `game.exe-dir` work too. `game = "github:…"` uses that package instead of the one
the mods name.

Before moving to another copy, apply with an empty set, or the old one keeps its files. Paths
can be relative to the file's folder.

## Settings

Packages say where their settings file is and what they need in it. Your set can override that, as
above, and so can the game's file, for every set:

```toml
[mods."github:btrepp/game-mods#bepinex-il2cpp"]
enabled = false # only while a mod requires it
settings.Logging.UnityLogListening = false
```

The game's file wins over the sets and mods that require a package, and those win over the package
itself.
If two mods disagree and no set around them settles it, modset stops until you pick.

`plan` shows any that have drifted, and `apply` sets them again. Everything else in the file is
left alone. When nothing asks for a setting any more, its old value comes back, unless it was
changed since.

## Launch options

If the mods need a Steam launch option, `apply` sets it and clears it again when they're gone. It
never replaces one you set yourself: to combine them, put the result in the game's file.

```toml
launch.command = "mangohud ./run_bepinex.sh %command%" # at the top, above [mods]
```

This asks the running Steam through its debug interface, which is off until you create
`~/.local/share/Steam/.cef-enable-remote-debugging` and restart Steam. While it's on, any program
on the computer can control Steam. Without it, modset prints the option for you to set.

## Making a package

A zip, 7z or tar.gz with a `modset.toml`, at the top or in its one folder:

```toml
description = "One button in the song list jumps to a random song."
game = "github:btrepp/game-mods#stage-tour"

[requires] # a name to use in this file = where it is
bepinex = "github:btrepp/game-mods#bepinex-il2cpp"

[platform.any]
# path in the package = path in the game folder
files."RandomSong.dll" = "BepInEx/plugins/stage-tour-random-song/RandomSong.dll"

[settings.bepinex.Logging] # overrides that package's settings
UnityLogListening = false
```

Put it on a GitHub release, or anywhere else, and it can be installed. On its page, you can tell
people to run `modset add <game> <where it is>` and `modset apply <game>`.

To package someone else's mod, there's nothing to zip or rehost. Put only a `modset.toml` online,
with a `source` that points at their download. In a GitHub release, call it `<package>.toml`.

Every mod says which builds of the game it's for, with one section for each. Only a set, with no
files or settings of its own, can leave them out.

- `[platform.any]` is for everything without a section of its own. Use it for scripts, settings,
  textures, most .NET mods and anything else that isn't tied to a build.
- `linux-`, `windows-` and `macos-`, with `x64` or `arm64`, are for one build. So are `linux-x86`
  and `windows-x86`. Only that section is used then, not `any` as well.

The rest is optional:

| Key | Is |
|---|---|
| `settings-file` | where its settings are, if that file is ini-style |
| `by-hand` | says why modset can't install it yet |
| `[platform.<build>]` `files` | what to install: path in the package = path in the game folder |
| `source.url`, `source.sha256` | someone else's download that has the files, so you needn't rehost it |
| `launch.command` | a Steam launch option |
| `launch.dll-overrides` | DLLs in the game folder that Proton should use over its own |
| `[settings.<name>]` | values to override in a package from `requires`, by section |
| `[settings.self]` | values it needs in its own `settings-file`, by section |

Paths are in the game folder, unless they start with `%EXE_DIR%/` or with `%LOCALAPPDATA%/`, the
player's local app data. For a Windows game on Linux, that's in its Proton prefix.

A game is a package too, so that every mod for it needn't repeat this. It has nothing else, and
mods name it as `game`:

```toml
description = "MechWarrior 5: Clans"

[game]
steam = 2000890
exe-dir = "MW5Clans/Binaries/Win64" # where its program is: %EXE_DIR% in any package's paths
```

If there isn't one for your game yet, put one online next to your mod. A mod loader that works
with several games leaves `game` out. `src/mods/` has examples of mods, loaders and games.

## Not there yet

Files anywhere else, settings in files that aren't ini-style, finding games from stores other
than Steam, and going back after an update (keep a copy of the `.lock`).
