# modset

modset is a command-line mod manager. You list the mods you want in a set, and it makes the game's
folder match: it downloads them and whatever they require, changes the settings they need, and takes
it all out again when you're done. It's made for Linux, mainly SteamOS and Bazzite. There are
versions for Windows and macOS too, with less testing: a few automatic tests on Windows, and none on macOS.

It's a first version, and only some of it has been used on a real game. See
[what's been tested](https://github.com/btrepp/game-mods/blob/main/src/apps/modset/README.md#status).

- [Sets](sets.md): keep several for a game, switch, change settings, use modpacks, uninstall
- [Making a package](packages.md): share a mod, or a definition for someone else's
- [Format reference](format.md): everything that can go in a `modset.toml` or a set
- [Catalogue](catalogue.md): the mods and games in this repo, and how to install the mods
  by hand if you'd rather not use modset

## Why

You want to play the game. But a modded game is often a pile of small jobs: this mod needs that loader,
the loader needs a setting changed, two mods want different values, and one was made for an older version
of the game, so somebody has to fork it. You do it by hand, and it works. Then the game updates, or you
get a new computer, and nobody remembers what was done.

modset has you write that down once, in a file that it can apply, check and undo:

- **You have the last word.** Any setting, download or whole package that a mod brings in can be
  [overridden](sets.md#overrides) in your set, without forking the mod. To share
  that, or to fix the mod itself, [wrap it in one of your own](packages.md#building-on-someone-elses-mod).
- **Nobody is in charge.** There's no account, no central list and nobody to ask. A package's name is
  where it is: a git repo, a release or any link. Host your own, or point at someone else's.
- **It's the same next time.** The exact downloads are locked with their checksums, so a set works the
  same on another computer, or next year if the downloads are still there.
- **It's only data.** A package says what goes where. There are no install scripts to trust or to fix.
- **You can leave.** It takes out what it put in, and puts settings back. The mods here also come with
  the steps to do it all by hand.

If you know NixOS, it's that idea, for mods.

## Install

Download the newest one. It's a single program, with nothing else to install.

| For | Download |
|---|---|
| Linux, SteamOS included (x64) | [modset-linux-x64.tar.gz](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-linux-x64.tar.gz) |
| Windows (x64) | [modset-windows-x64.zip](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-windows-x64.zip) |
| macOS, Apple and Intel (not tested) | [modset-macos.tar.gz](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-macos.tar.gz) |

Then open a terminal in the folder you downloaded it to.

### Linux

```sh
tar -xzf modset-linux-x64.tar.gz
mkdir -p ~/.local/bin
mv modset ~/.local/bin/
~/.local/bin/modset help
```

On most systems `~/.local/bin` is on your `PATH`, so from a new terminal it's just `modset`. If it
isn't found, use the full path.

With nix, you can run it without downloading anything:

```sh
nix run github:btrepp/game-mods#modset -- help
```

### Windows

In PowerShell:

```powershell
Expand-Archive modset-windows-x64.zip -DestinationPath $HOME\modset
& $HOME\modset\modset.exe help
```

To type only `modset`, add that folder to your `PATH`. This does it for the open window:

```powershell
$env:Path += ";$HOME\modset"
```

### macOS

macOS stops programs it doesn't know from a browser. The `xattr` line allows this one. If it says
`No such xattr`, there was nothing to allow.

```sh
tar -xzf modset-macos.tar.gz
xattr -d com.apple.quarantine modset
sudo mkdir -p /usr/local/bin
sudo mv modset /usr/local/bin/
modset help
```

## Your first mod

Quit the game, then:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

`stage-tour` is your name for the set, so call it what you like. `add` puts the mod in the set, and
makes the set if there isn't one. `apply` makes the game match it. The mod knows which game it's for.

This one needs a [Steam launch option](sets.md#launch-options) on Linux. `apply` offers to restart Steam to
set it, or shows you what to paste. The mod won't load without it.

To take it out again:

```
modset unapply stage-tour
```

The [catalogue](catalogue.md) has the line for each mod here.

## Commands

| Command | Does |
|---|---|
| `modset list [GAME]` | shows your sets by game, and which are applied. With part of a game's name, only shows that game's |
| `modset add SET MOD` | puts a mod in a set, and makes the set if need be |
| `modset remove SET MOD` | takes it out of the set |
| `modset plan SET` | shows what `apply` would change |
| `modset apply SET` | makes the game match the set, instead of any other |
| `modset unapply SET` | takes its mods out of the game, but keeps the set |
| `modset update SET` | picks the newest releases, for the next `apply` |

Only `apply` and `unapply` change a game. A mod is given by [where it is](format.md#addresses), like
`github:owner/repo`.

These can go with any command:

| Option | Is |
|---|---|
| `--config DIR` | the folder with your sets, instead of the [usual one](sets.md#where-sets-are) |
| `--steam DIR` | Steam's folder, if modset doesn't find it |

## Is it safe?

- Packages are data, so nothing in one runs when it's installed. The mods themselves do run in the
  game, so only use ones you trust.
- modset only changes files that it wrote, and single settings in files that are yours. One of those
  is Steam's own, for [launch options](sets.md#launch-options), and you can turn that off. If something
  else is in the way, it changes nothing and says which files.
- Every download has a checksum. You get the same files each time, until you `update`.
- It won't change files while the game is running. On Windows it can't tell, so quit the game
  yourself.

## Not there yet

- Files outside the game folder and the player's local app data.
- Settings in files that aren't ini-style or JSON.
- Patching the game's own files. It can [patch other mods](packages.md#building-on-someone-elses-mod).
- Logging in anywhere. For a download that needs an account, like those on Nexus, you
  [get the file yourself](sets.md#a-download-that-needs-an-account), and modset does the rest.
- Finding games from stores other than Steam. You can
  [say where one is](sets.md#a-game-outside-steam).
- Going back after an update. You can [keep a copy of the lock](sets.md#updating-and-going-back).
