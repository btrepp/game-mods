# modset

Makes a game's folder match a set of mods. Working name, first version. It has installed and
updated the MechWarrior 5: Clans mods in the real game on Linux; the other mods have only been
installed in stand-in game folders.

To install a mod:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

`stage-tour` is a set of mods, which you can call what you like. `add` puts the mod in it, and makes
it if there isn't one. `apply` makes the game match it; the mods know which game they're for.

| Command | Does |
|---|---|
| `modset list` | shows your sets by game, and which are applied; `list <game>` only shows that game's |
| `modset add <set> <mod>` | puts a mod in a set |
| `modset remove <set> <mod>` | takes it out |
| `modset plan <set>` | shows what `apply` would change |
| `modset apply <set>` | makes the game match the set, instead of any other |
| `modset unapply <set>` | takes its mods out of the game, but keeps the set |
| `modset update <set>` | picks the newest releases, for the next `apply` |

Only `apply` and `unapply` touch a game.

To get it, download the newest one. It's one program, with nothing to install:

| For | File | Your sets are in |
|---|---|---|
| Linux, SteamOS included | [`modset-linux-x64.tar.gz`](https://github.com/btrepp/game-mods/releases/latest/download/modset-linux-x64.tar.gz) | `~/.config/modset/sets/` |
| Windows | [`modset-windows-x64.zip`](https://github.com/btrepp/game-mods/releases/latest/download/modset-windows-x64.zip) | `%APPDATA%\modset\sets\` |
| macOS, both kinds | [`modset-macos.tar.gz`](https://github.com/btrepp/game-mods/releases/latest/download/modset-macos.tar.gz) | `~/.config/modset/sets/` |

With nix, `nix run github:btrepp/game-mods#modset -- help` runs it instead. On Windows and macOS
it's had automatic tests, but no real game yet. macOS stops programs it doesn't know from a
browser: allow it with `xattr -d com.apple.quarantine modset`.

`apply` also installs what the mods require, and removes what nothing requires any more.

- `stage-tour.lock`, next to the set, holds exactly what was picked, with checksums, so you get the
  same files until you `update`.
- It only touches files it wrote (listed in `.modset.json` in the game folder). If a file is in
  the way, it changes nothing and says which. Files you edited are left alone.
- If Steam has updated the game since your last `apply`, `plan` and `apply` say so, in case a mod
  no longer works with it.
- Files that a mod's own `install.sh` or you put there aren't modset's, so it won't remove them.
  Uninstall those first, or [leave them to yourself](#something-you-installed-yourself).
- Packages are data: nothing in one runs at install time. The mods themselves still run in the
  game, so only list ones you trust.

## Sets and modpacks

A game can have several sets. To switch, `apply` another one: it removes the mods that only the
old set had. Each set remembers exactly what was picked for it, so going back gives you the same
files.

A set is a file, which you can also edit yourself:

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
So it can go online as a modpack, for others to add to a set of theirs:

```
modset add mercs github:someone/their-pack
modset apply mercs
```

Sets can require other sets, as deep as you like. One of your own is `set:<name>`:

```toml
[requires]
base = "set:mercs-base" # or: modset add mercs-vr set:mercs-base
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

A set can also have an `[override]` section. It adds no mods, but changes how the ones it brings in,
and anything they require, are installed. For example, where to get them from:

```toml
[override]
# a folder with a modset.toml, for developing a mod
"github:btrepp/game-mods#stage-tour-random-song" = { path = "/home/me/game-mods/result" }
# a fork or mirror
"github:someone/their-mod" = { from = "https://my.host/their-mod.zip" }
# a mirror of the download a package points at; its checksum still has to match
"github:btrepp/game-mods#bepinex-il2cpp" = { source = "https://my.host/bepinex.zip" }
```

Paths can be relative to the set's folder. Only the set you apply has a say in this, not ones inside
it.

## Which build of the game

Packages can differ by build: a mod loader for a game's Linux build is a different download from
the one for Windows. modset looks at the game's program to see which it is, so a Windows game on
Proton gets the Windows files. To use another, say so. This works for required packages too:

```toml
[override]
"github:btrepp/game-mods#bepinex-il2cpp" = { platform = "windows-x64" }
```

## Something you installed yourself

If you already have a mod, or a loader that mods require, say so in the set instead of
installing it twice. This also works for ones it can't install itself:

```toml
[override]
"github:btrepp/game-mods#ue4ss" = { external = true }
```

Its files are then yours to install, update and remove. modset only warns if some seem to be
missing. It still handles the rest: settings, launch options and whatever else the mod requires.
If modset had installed it before, it removes its own copy first, so apply before installing yours.

## Which game

Mods name their game's package, which knows its Steam ID and where its program is. All the mods in a
set have to name the same one, unless the set names one itself, with `game = "github:…"` under its
description.

For a copy that isn't Steam's, say where it is:

```toml
[override]
"github:btrepp/game-mods#stage-tour" = { game-path = "/home/me/Games/STAGE TOUR" }
```

Before moving to another copy, `unapply` the set, or the old one keeps its files.

## Settings

Packages say where their settings file is and what they need in it. A set can change that for
anything it requires, loaders included:

```toml
[requires]
bepinex = "github:btrepp/game-mods#bepinex-il2cpp"

[settings.bepinex.Logging]
UnityLogListening = false
```

What a package says about another's settings wins over what that one says itself. If two mods
disagree, and no set around them settles it, modset stops until yours does.

`plan` shows any that have drifted, and `apply` sets them again. Everything else in the file is
left alone. When nothing asks for a setting any more, its old value comes back, unless it was
changed since.

## Launch options

If the mods need a Steam launch option, `apply` sets it, and clears it again when they're gone. It
never replaces one you set yourself, unless the set has one that does both:

```toml
[platform.any]
launch.command = "mangohud ./run_bepinex.sh %command%"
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
people to run `modset add <set> <where it is>` and `modset apply <set>`.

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
