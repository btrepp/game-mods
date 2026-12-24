# modset

modset is a command-line mod manager. You list the mods you want in a set, and it makes the game's
folder match: it downloads them and whatever they require, changes the settings they need, and takes
it all out again when you're done. It's made for Linux, mainly SteamOS and Bazzite. There are
versions for Windows and macOS too, which only get automatic tests.

It's a first version, and only some of it has been used on a real game. See
[what's been tested](https://github.com/btrepp/game-mods/blob/main/src/apps/modset/README.md#status).

- [Getting started](start/README.md): install it, add your first mod, and is it safe?
- [Sets](sets/README.md): keep several for a game, switch, change settings, use modpacks, uninstall
- [Overrides](overrides/README.md): change anything a mod brings in, without forking it
- [Making a package](packages/README.md): share a mod, or a definition for someone else's
- [Format reference](format/README.md): everything that can go in a `modset.toml` or a set
- [Catalogue](catalogue/README.md): the mods and games in this repo, and how to install the mods
  by hand if you'd rather not use modset

## Why

You want to play the game. But a modded game is often a pile of small jobs: this mod needs that loader,
the loader needs a setting changed, two mods want different values, and one was made for an older version
of the game, so somebody has to fork it. You do it by hand, and it works. Then the game updates, or you
get a new computer, and nobody remembers what was done.

modset has you write that down once, in a file that it can apply, check and undo:

- **You have the last word.** Any setting, download or whole package that a mod brings in can be
  [overridden](overrides/README.md) in your set, without forking the mod. To share
  that, or to fix the mod itself, [wrap it in one of your own](packages/building-on.md).
- **Nobody is in charge.** There's no account, no central list and nobody to ask. A package's name is
  where it is: a git repo, a release or any link. Host your own, or point at someone else's.
- **It's the same next time.** The exact downloads are locked with their checksums, so a set works the
  same on another computer, or next year if the downloads are still there.
- **It's only data.** A package says what goes where. There are no install scripts to trust or to fix.
- **You can leave.** It takes out what it put in, and puts settings back. The mods here also come with
  the steps to do it all by hand.

If you know NixOS, it's that idea, for mods.
