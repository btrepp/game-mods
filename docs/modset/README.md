# modset

A command-line mod manager. You list the mods you want in a file, called a set, and modset makes the
game match it. It downloads the mods and what they require, changes the settings they need, and can
undo all of it.

It's made for Linux, mainly SteamOS and Bazzite. The Windows and macOS versions only get automatic
tests. It's a first version: see
[what's been tested](https://github.com/btrepp/game-mods/blob/main/src/apps/modset/README.md#status).

- [Getting started](start/README.md)
- [Sets](sets/README.md): your lists of mods
- [Overrides](overrides/README.md): change what a mod brings in
- [Making a package](packages/README.md): share a mod
- [Format reference](format/README.md): every key
- [Catalogue](catalogue/README.md): the mods and games in this repo, with steps to install by hand

## Why

You just want to play the game. But one mod needs a loader, the loader needs a setting changed, two
mods want different values, and another only works after somebody forks it. You sort it all out by
hand. Then the game updates, or you get a new computer, and you do it again.

With modset you write it down once:

- **You can override anything.** Settings, downloads and whole packages, in your own set, without
  forking the mod. To share your changes, [wrap the mod in one of your own](packages/building-on.md).
- **No account or central list.** A package's name is where it is: a git repo, a release or a link.
- **Same files every time.** Downloads are locked by checksum.
- **No install scripts.** A package only says what goes where.
- **It uninstalls cleanly.** It removes its files and puts the old settings back.

It's the idea behind NixOS, for mods.
