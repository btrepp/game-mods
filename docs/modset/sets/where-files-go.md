# Where the files go

On Linux, `apply` doesn't put mods in the game's folder. They go in a folder of modset's, and Steam starts the
game with that layered over its own. The game sees both as one. Its real folder stays as Steam made it, so an
update or a file check never undoes your mods.

What the game writes to its folder goes in modset's folder too:

```
~/.local/share/modset/layers/<game>/files
```

All of a game's sets share it, and `unapply` leaves what the game wrote there. Most games keep saves
elsewhere, so this changes nothing for them. For one that keeps saves in its own folder:

- Without mods, it won't see saves that you made with them. `unapply` says where they are.
- Steam Cloud doesn't see them either.

If the game changes one of its own files, it keeps seeing that changed copy, even after Steam updates the file. To
use the new one, delete the copy. After an update, `apply` your set again, so that settings your mods change go in the
new files.

Settings in `%APPDATA%` and `%LOCALAPPDATA%` are changed where they are.

## Copying instead

To copy mods into the game's folder, put this in `config.toml`, next to your `sets` folder:

```toml
files = "copy"
```

Then apply your sets again. modset moves what it installed. It also always copies:

- on Windows and macOS
- if Steam is from Flatpak
- for [games outside Steam](../overrides/outside-steam.md)
