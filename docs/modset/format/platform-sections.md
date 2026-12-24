# Platform sections

The `<build>` in `[platform.<build>]` is one of the [platforms](platforms.md). It has what to install
for that build, on top of what `[platform.any]` has. A mod with no sections is for every build. [Settings](settings.md) don't go here, as they're the
same for all of them.

| Key | Is |
|---|---|
| `files."from" = "to"` | a file or folder in the package, and its [path](paths.md) in the game folder. A folder brings everything in it. `"."` is the top |
| `patches."file" = "patch"` | the [path](paths.md) of a file that this or another package installs, and a BPS patch for it in this package. See [an example](../packages/building-on.md) |
| `hide = ["path"]` | the game's own files or folders that have to be out of the way, by their [path](paths.md). modset hides or renames them, and puts them back when you uninstall the mod |
| `source.url` | someone else's archive to take the files from, instead of the package. An `https://` or `file:///` link |
| `source.page` | instead of `source.url`, the web page it's on, for a download that needs an account. Players [get it themselves](../sets/manual-downloads.md) |
| `source.sha256` | that archive's checksum, in lower case. Needed with a `source` |
| `launch.command` | what to run instead of the game, as in a Steam launch option. `%command%` is the game |

With a `source`, `files` come from that archive. Patches always come from the package.

On Proton, modset sets `WINEDLLOVERRIDES` for every DLL that goes next to the game's program. Packages don't
have to.
