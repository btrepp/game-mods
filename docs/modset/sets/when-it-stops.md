# When it stops

If something's wrong, `apply` says why and changes no files.

| It says | Do |
|---|---|
| `in the way (changed since modset wrote it)` | You, or the game, changed a mod's file. [Keep that in your set](your-changes.md), or delete the file to have the mod's again. |
| `in the way (not modset's)` | If you installed that mod yourself, uninstall it, or make it [external](../overrides/installed-yourself.md). Otherwise move the file it names. |
| `download these yourself` | Put the files it lists in [the folder it names](manual-downloads.md). |
| `you haven't agreed to the launch command` | Apply in a terminal, and say yes if you [trust it](launch-options.md#commands-from-mods). |
| `quit the game first` | Quit it, and apply again. |
| `start the game once first` | The game hasn't made its settings folder yet. Start it, quit, and apply again. |
| `… and … disagree on …` | Pick a value in [your set's settings](settings.md). |
| `its mods work with several games` | [Add the game](../overrides/which-game.md) to your set. |
| `… has to say where … goes` | Use the mod that puts it in your game, or [say it in your set](../format/keys.md#putting-a-package-in-a-folder). |
| `what requires it has no modset.lock` | The mod's author has to [add one](../packages/publish.md#lock-its-versions). Until then, [say which version](updating.md#one-mods-version) in your set. |
| `these mods are for different games` | Take one out, or [say which game it is](../overrides/which-game.md). |
| `… has nothing for this build of the game` | The mod isn't for your build. You can [use another one's files](../overrides/another-build.md), if you know they work. |
| `… both install …` | Two mods have the same file. Take one out, or [pick whose to use](../overrides/same-files.md). |
| `… has changed: its checksum should be …` | The file at that link is a different one now. Run `modset update`. If it still says so, the package needs fixing. |
| `the patch is for another version of that file` | The game or the other mod has updated since. See if the mod with the patch has too, with `modset update`. Otherwise take it out until it has. |
| `… is a web page, not a file` | The site wants you to log in for that download. The package needs [`source.interactive`](../format/platform-sections.md). |
| `mods can't be layered over the game` | If the game is still closing, wait a little. Otherwise [copy them instead](where-files-go.md#copying-instead). |
| `modset didn't start the game` | It says why. To play without mods, clear the game's launch option in Steam. |
| `` `modset bisect` isn't done with it `` | [Finish it](updating.md#finding-what-broke-it), or run `modset bisect SET stop`. |
| `it's still running` | The game hasn't fully closed. Wait a little, or stop it in Steam. |
| `its mods aren't in … any more` | modset's folder for the game was deleted. Apply your set again. |
| `your Steam launch option is in the way` | Say yes to replace yours, or put one that does both in [your set](launch-options.md). The mods' files are already installed. |
