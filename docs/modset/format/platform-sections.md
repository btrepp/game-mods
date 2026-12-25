# Platform sections

The `<build>` in `[platform.<build>]` is one of the [platforms](platforms.md). It has what to install
for that build, on top of what `[platform.any]` has. A mod with no sections is for every build. [Settings](settings.md) don't go here, as they're the
same for all of them.

| Key | Is |
|---|---|
| `files."from" = "to"` | a file or folder in the package, and its [path](paths.md) in the game folder. A folder brings everything in it. `"."` is the top |
| `edits` | [changes](#edits) to files of the game, or that this or another package installs |
| `hide = ["path"]` | the game's own files or folders that have to be out of the way, by their [path](paths.md). modset hides or renames them, and puts them back when you uninstall the mod |
| `source.url` | someone else's archive to take the files from, instead of the package. An `https://` or `file:///` link, or [a file on Nexus](#files-on-nexus) |
| `source.interactive` | `true` if a person has to download it, like when the site wants an account. `source.url` is then the web page it's on, and players [get it in their browser](../sets/manual-downloads.md). Not for Nexus, where modset knows |
| `source.sha256` | that archive's checksum, in lower case. Needed with a `source` |
| `launch.command` | what to run instead of the game, as in a Steam launch option. `%command%` is the game. Players [have to agree to it](../sets/launch-options.md#commands-from-mods) |

With a `source`, `files` come from that archive. So does the program of a [tool](../packages/tool.md), from the one in
`[platform.any]`. What edits use always comes from the package.

## Edits

Each is a `[[platform.<build>.edits]]` of its own, and they're made in that order. Edits by what a package requires
go before its own. See
[an example](../packages/building-on.md#compatibility-fixes).

| Key | Is |
|---|---|
| `file` | the [path](paths.md) of the file in the game folder |
| `tool` | the [tool](../packages/tool.md) that makes the edit, by its name in `[requires]` |
| `args` | values for the tool, by name. Its README says which it takes |
| `with` | files in this package for the tool, by name, like `with.patch = "a.bps"` |

## Files on Nexus

`nxm://<game>/mods/<mod>/files/<file>` is one exact file on Nexus Mods, like
`nxm://mechwarrior5mercenaries/mods/1009/files/13475`. The names and numbers are in the address of its download page:
`nexusmods.com/<game>/mods/<mod>?tab=files&file_id=<file>`. Leave out the `?key=…` that Nexus's own `nxm://` links
have, as that's only for you.

Players [get it in their browser](../sets/manual-downloads.md). modset doesn't take over `nxm://` links from other mod
managers.

## Proton

On Proton, modset sets `WINEDLLOVERRIDES` for every DLL that goes next to a program of the game. Packages don't
have to.
