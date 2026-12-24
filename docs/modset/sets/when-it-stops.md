# When it stops

If something's wrong, `apply` changes no files and says why. The usual ones:

| It says | Do |
|---|---|
| `in the way (not modset's, or changed since)` | If you installed that mod yourself, uninstall it, or make it [external](../overrides/installed-yourself.md). Otherwise move the file it names. |
| `quit the game first` | Quit it, and apply again. |
| `start the game once first` | The mod changes settings that the game hasn't made a folder for yet. Start the game, quit, and apply again. |
| `… and … disagree on …` | Pick a value in [your set's settings](settings.md). |
| `these mods are for different games` | Take one out, or [say which game it is](../overrides/which-game.md). |
| `… has nothing for this build of the game` | The mod isn't for your build. You can [use another one's files](../overrides/another-build.md), if you know they work. |
| `… both install …` | Two mods have the same file. Take one out. |
| `… has changed: its checksum should be …` | The file at that link is not the one that was picked. If you expected a new one, `modset update`. If it still says so, the package needs fixing. |
| `your Steam launch option is in the way` | Put one that does both in [your set](launch-options.md). The mods' files are installed by then, only the option isn't. |
