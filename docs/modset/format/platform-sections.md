# Platform sections

The `<build>` in `[platform.<build>]` is one of the [platforms](platforms.md). Everything in it is
optional.

| Key | Is |
|---|---|
| `files."from" = "to"` | a file or folder in the package, and its [path](paths.md) in the game folder. A folder brings everything in it. `"."` is the top |
| `patches."file" = "patch"` | the [path](paths.md) of a file that this or another package installs, and a BPS patch for it in this package. See [an example](../packages/building-on.md) |
| `source.url` | someone else's archive to take the files from, instead of the package. An `https://` or `file:///` link |
| `source.page` | instead of `source.url`, the web page to get it from, if it can't be linked to. Players then [get it themselves](../overrides/account-downloads.md) |
| `source.sha256` | that archive's checksum, in lower case. Needed with a `source` |
| `launch.command` | a Steam launch option, where `%command%` is the game |

With a `source`, `from` starts at the top of that archive. Patches are always in the package itself.

Some mods work by putting a DLL next to the game's program, with the name of one of Windows' own. Windows
uses that one first by itself. Proton has to be told, so modset puts a `WINEDLLOVERRIDES` for every DLL
there in front of the launch command. A package has nothing to say about it.
