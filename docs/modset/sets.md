# Sets

A set is a list of mods for one game, in a file of yours. Every command except `list` takes one.

- [Where sets are](#where-sets-are)
- [Changing a set](#changing-a-set)
- [Several sets for a game](#several-sets-for-a-game)
- [Modpacks and sets in sets](#modpacks-and-sets-in-sets)
- [Settings](#settings)
- [Launch options](#launch-options)
- [Which game](#which-game)
- [Overrides](#overrides)
- [Updating and going back](#updating-and-going-back)
- [Uninstalling](#uninstalling)
- [When it stops](#when-it-stops)

## Where sets are

| On | In |
|---|---|
| Linux, macOS | `~/.config/modset/sets/` |
| Windows | `%APPDATA%\modset\sets\` |

A set called `mercs-vr` is `mercs-vr.toml` in there. Names can have letters, digits, `-`, `_` and
`.`, but can't start with a `.`.

## Changing a set

`modset add` and `modset remove` change it for you, and keep the rest of the file as it was. Or edit
it yourself:

```toml
# ~/.config/modset/sets/mercs.toml
description = "Mercs with gyro aim."

[requires] # any short name = where the mod is
input = "github:btrepp/game-mods#mw5-mercs-steam-input"

[platform.any]
```

Either way, nothing happens to the game until you apply it:

```
modset plan mercs
modset apply mercs
```

You only list the mods you want. modset gets what they require, and removes it once nothing requires
it any more.

A set is a mod without files of its own, so it needs what every mod does: a `description` and a
`[platform.any]`. That says it's for any build of the game; the mods in it say which builds they have
files for. The [format reference](format.md#sets) has everything else that can go in it.

## Several sets for a game

A game has whichever set you applied last. To switch, apply another:

```
modset apply mercs
modset apply mercs-vr
```

The second one removes what only `mercs` had, puts back the settings it changed, and leaves what they
share. Each set remembers exactly which downloads were picked for it, so going back gives you the
same files.

`modset list` shows your sets under each game, and marks the applied one. A set you wrote by hand is
under "Not for a game yet" until you `apply` or `update` it.

## Modpacks and sets in sets

A modpack is just a set that's online, and to modset it's a mod like any other. Add it like one:

```
modset add mercs git+https://github.com/someone/song-mods#their-pack
modset apply mercs
```

To use one of your own sets in another, its address is `set:` and its name:

```
modset add mercs-vr set:mercs
```

Or in the file:

```toml
description = "Everything in mercs, and a pack."

[requires]
base = "set:mercs"
pack = "git+https://github.com/someone/song-mods#their-pack"

[platform.any]
```

Sets can go in sets as deep as you like. If they disagree on a [setting](#settings) or a
[launch command](#launch-options), the outermost wins: your set over a pack, and the pack over the
mods in it.

To share a set of yours, see [publishing a modpack](packages.md#a-modpack).

## Settings

Mods come with the settings they need. Your set can change those, or make others, for anything in its
`[requires]`:

```toml
description = "Random songs, with a console window."

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[platform.any]

[values.bepinex.config."Logging.Console"] # the name from [requires], its settings file, the section
Enabled = true
```

BepInEx would be installed anyway, as the mod requires it. It's listed here so that it has a name to
use in `[values]`. `config` is what BepInEx's package calls its settings file. The
[catalogue](catalogue.md) says which files each package has.

A game's own settings work the same way, if its package has the file. Say which game it is, and use
`game` as the name:

```toml
description = "Clans, without motion blur."
game = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"

[platform.any]

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

Who wins, from last to first:

1. what a package says about its own settings
2. what a package that requires it says
3. what a set around that one says, and so on outwards

So your set always has the last word. If two mods next to each other disagree, modset stops and says
which setting it is. Require that package in your set and pick a value there.

`plan` shows settings that have changed since, and `apply` makes them again. The rest of the file
stays as it is. When nothing asks for a setting any more, its old value comes back, unless it was
changed since.

You can also edit a settings file that came with a mod, like UE4SS's `UE4SS-settings.ini`. From then
on it's yours: updates to the mod don't replace it, and uninstalling leaves it.

## Launch options

Some mods need a Steam launch option. modset works out which one, and `apply` offers to set it:

```
  Steam launch option to set: ./run_bepinex.sh %command%
  Restart Steam now to do that? If not, you can set it yourself. [y/N]
```

If you say yes, it closes Steam, changes that one option and starts Steam again. If you say no, it
shows what to paste into the game's Properties in Steam. Either way, `modset plan` says when it's right.
When you take the mods out, `unapply` offers to clear it, or reminds you to.

To always do the same, make a file `config.toml` in the `modset` folder that has your `sets` folder:

```toml
launch-options = "restart"
```

| Value | Does |
|---|---|
| `"ask"` | asks each time there's something to change. This is what it does without the file |
| `"restart"` | restarts Steam without asking |
| `"paste"` | only shows what to paste |
| `"debug"` | changes it in the running Steam, without a restart. See below |

It doesn't restart Steam while a game is running, in SteamOS's Game Mode, or if Steam is from Flatpak.
Then it shows what to paste instead. It also does that if you run it from a script with `"ask"`.

Steam keeps launch options in `userdata/<you>/config/localconfig.vdf`. modset keeps a copy from before
its last change next to it, as `localconfig.vdf.modset-backup`. If more than one person uses Steam on
the computer, it changes the option for whoever logged in last.

It never replaces an option that you set yourself, unless your set has one that does both:

```toml
description = "Random songs, with MangoHud."

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
launch.command = "mangohud ./run_bepinex.sh %command%"
```

On Proton, modset puts the `WINEDLLOVERRIDES` that the mods need in front, so leave it out of yours.

### Without a restart

`"debug"` uses Steam's debug interface. That's off until you create an empty file called
`.cef-enable-remote-debugging` in Steam's folder and restart Steam. On Linux:

```sh
touch ~/.local/share/Steam/.cef-enable-remote-debugging
```

**While it's on, any program on the computer can control Steam.** Delete the file and restart Steam
to turn it off.

## Which game

You don't have to say: the mods name their game. All the mods in a set have to come to the same one.

If two mods name the same game by different addresses, put the one to use in your set, before
`[requires]`:

```toml
description = "Two mods that name the game differently."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
```

## Overrides

`[override]` changes how packages are installed. It covers everything your set brings in, including
what other mods require, and is by [address](format.md#addresses) instead of short name. It doesn't
add any mods.

Only the set you apply has a say. An `[override]` in a set inside it, or in a modpack, does nothing.

### A mirror or a fork

`from` gets the package from another address:

```toml
[override]
"github:someone/their-mod" = { from = "https://my.host/their-mod.zip" }
```

`source` is for a package that points at someone else's download. It gets only that download from
elsewhere, and its checksum still has to match:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp" = { source = "https://my.host/bepinex.zip" }
```

### A folder on your computer

`path` uses a folder with a `modset.toml` in it. It's for
[trying a package before you publish it](packages.md#try-it-before-you-publish):

```toml
[override]
"github:someone/song-timer" = { path = "/home/me/song-timer" }
```

A relative path starts from the folder your sets are in. On Windows, write paths in single quotes,
like `'C:\mods\song-timer'`.

### A download that needs an account

modset can't log in to sites like Nexus. If a mod has a download from one, `apply` says which page it's
on. Get the file from there, and say where it is:

```toml
[override]
"github:someone/their-mod" = { source = "file:///home/me/Downloads/their-mod.zip" }
```

It has to be the exact version that the package is for, so modset checks it. It keeps its own copy with
its downloads, and installs and removes the mod like any other.

### Another build of the game

modset looks at the game's program to see which build it is, so a Windows game on Proton gets
Windows files. If it can't tell or gets it wrong, say which [platform](format.md#platforms) to use for
each package:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp" = { platform = "windows-x64" }
```

### Something you installed yourself

If you already have a mod, like a loader, say so instead of installing it twice:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/ue4ss" = { external = true }
```

Its files are then yours to install, update and remove. modset only warns if some seem to be missing.
It still sees to the settings, the launch option and whatever else the mod requires.

If modset had installed it before, it removes its own copy at the next `apply`. So apply first, then
install yours.

### A game outside Steam

Give the game's package a `game-path`:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/stage-tour" = { game-path = "/home/me/Games/STAGE TOUR" }
```

To move to another copy later, `unapply` the set first, or the old copy keeps its files.

For these games, launch options are yours to set. On Linux and macOS, mods with files or settings in
`%LOCALAPPDATA%` don't work, as modset only knows where that is for Steam's games.

## Updating and going back

`mercs.lock`, next to `mercs.toml`, has the exact download and checksum of every package. That's why
nothing changes until you ask for newer ones:

```
modset update mercs
modset apply mercs
```

There's no command to go back, so keep a copy of the lock before you update. To go back, put the copy
in place of the new one and apply. That works for as long as the old files are still online, or in
modset's cache.

Packages from a local folder aren't in the lock: you get whatever is in the folder. The set files
themselves aren't either.

If Steam has updated the game since your last `apply`, `plan` and `apply` say so, in case a mod no
longer works with it.

## Uninstalling

Quit the game first.

One mod:

```
modset remove mercs github:btrepp/game-mods#mw5-mercs-steam-input
modset apply mercs
```

All of a set's mods, keeping the set for later:

```
modset unapply mercs
```

To delete the set as well, `unapply` it, then delete its `.toml` and `.lock`.

To remove modset itself, `unapply` your sets, then delete the program and the `modset` folder that has
your sets. Also delete `~/.cache/modset` and `~/.local/state/modset` on Linux and macOS, or
`%LOCALAPPDATA%\modset` on Windows. The `downloads` folder in there can go at any time; modset gets
them again when it needs them. Leave `games` until your sets are unapplied, as it has
[what modset did](format.md#what-it-keeps-track-of).

modset never removes files that it didn't write. That goes for ones you added yourself,
 and ones that a mod or the game made while playing. If you changed a file since
modset wrote it, it says so and leaves it.

## When it stops

If something's wrong, `apply` changes no files and says why. The usual ones:

| It says | Do |
|---|---|
| `in the way (not modset's, or changed since)` | If you installed that mod yourself, uninstall it, or make it [external](#something-you-installed-yourself). Otherwise move the file it names. |
| `quit the game first` | Quit it, and apply again. |
| `start the game once first` | The mod changes settings that the game hasn't made a folder for yet. Start the game, quit, and apply again. |
| `… and … disagree on …` | Pick a value in [your set's settings](#settings). |
| `these mods are for different games` | Take one out, or [say which game it is](#which-game). |
| `… has nothing for this build of the game` | The mod isn't for your build. You can [use another one's files](#another-build-of-the-game), if you know they work. |
| `… both install …` | Two mods have the same file. Take one out. |
| `… has changed: its checksum should be …` | The file at that link is not the one that was picked. If you expected a new one, `modset update`. If it still says so, the package needs fixing. |
| `your Steam launch option is in the way` | Put one that does both in [your set](#launch-options). The mods' files are installed by then, only the option isn't. |
