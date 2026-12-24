# Format reference

Packages and sets are both [TOML](https://toml.io) files with the same format. A key that isn't here
is an error, so a typo won't go unnoticed.

- [Mods and games](#mods-and-games)
- [Top-level keys](#top-level-keys)
- [Platform sections](#platform-sections)
- [Settings](#settings)
- [Game section](#game-section)
- [Sets](#sets)
- [Addresses](#addresses)
- [Paths](#paths)
- [Platforms](#platforms)
- [Archives](#archives)
- [The lock](#the-lock)
- [What it keeps track of](#what-it-keeps-track-of)

## Mods and games

There are only two kinds of package:

- A **mod** has a `description` and at least one `[platform.<build>]`, even if that's empty. The rest is
  optional.
- A **game** has a `description` and `[game]`, and can have `[settings.<file>]`. Nothing else.

A mod loader is a mod that other mods require. A set or a modpack is a mod that requires others and has
no files of its own, so it usually has an empty `[platform.any]`. Those are only ways to use a mod, and
follow the same rules.

## Top-level keys

These go before the first `[section]`.

| Key | Is |
|---|---|
| `description` | what it is, in a line. Every package needs one |
| `game` | the address of the game's package. A mod for several games, like a loader, leaves it out. So does a set, unless [it has to settle it](sets.md#which-game) |

Then the sections:

| Section | Is |
|---|---|
| `[requires]` | what it needs, as `name = "address"`. The names are yours and only mean something in this file. `self` and `game` are taken |
| `[platform.<build>]` | [what to install](#platform-sections), for one build of the game |
| `[settings.<file>]` | [a settings file](#settings) of its own. The name is yours, and other packages use it too |
| `[values.<name>.<file>]` | [values](#settings) in a settings file of `self`, `game` or a package in `[requires]` |
| `[game]` | [facts about a game](#game-section), only in its own package |
| `[override]` | [changes to other packages](#sets). Only the one in the set you apply counts |

## Platform sections

The `<build>` in `[platform.<build>]` is one of the [platforms](#platforms). Everything in it is
optional.

| Key | Is |
|---|---|
| `files."from" = "to"` | a file or folder in the package, and its [path](#paths) in the game folder. A folder brings everything in it. `"."` is the top |
| `patches."file" = "patch"` | the [path](#paths) of a file that this or another package installs, and a BPS patch for it in this package. See [an example](packages.md#building-on-someone-elses-mod) |
| `source.url` | someone else's archive to take the files from, instead of the package. An `https://` or `file:///` link |
| `source.page` | instead of `source.url`, the web page to get it from, if it can't be linked to. Players then [get it themselves](sets.md#a-download-that-needs-an-account) |
| `source.sha256` | that archive's checksum, in lower case. Needed with a `source` |
| `launch.command` | a Steam launch option, where `%command%` is the game |

With a `source`, `from` starts at the top of that archive. Patches are always in the package itself.

Some mods work by putting a DLL next to the game's program, with the name of one of Windows' own. Windows
uses that one first by itself. Proton has to be told, so modset puts a `WINEDLLOVERRIDES` for every DLL
there in front of the launch command. A package has nothing to say about it.

## Settings

A package says which settings files it has, and gives each a name:

```toml
[settings.engine]
path = "%LOCALAPPDATA%/TheirGame/Saved/Config/Windows/Engine.ini"
format = "ini"
```

| Key | Is |
|---|---|
| `path` | [where it is](#paths) |
| `format` | `"ini"`, which is `key = value` lines and `[section]` headings, or `"json"` |

A loader has its own files, and a game's package has the game's.

Any mod or set can then set values in them, without knowing where they are.
`[values.<name>.<file>.<section>]` has the keys for one section:

```toml
[values.loader.config.Logging]
Enabled = false
Level = "Warning"

[values.game.engine."/Script/Engine.Engine"]
bSmoothFrameRate = "True"
```

- `<name>` is from `[requires]`, or `game` for the package that `game` names, or `self`.
- `<file>` is the name that package gave the file.
- For keys that are before any section in the file, or in a file without them, put them straight in
  `[values.<name>.<file>]`.
- JSON can have names in names, so there can be more after the file's name, like
  `[values.game.modlist.modStatus.SomeMod]`. An ini file only has sections. Values in a JSON list can't be
  set.
- Names with a `.` or `/` need quotes.
- Values are text, numbers or `true` and `false`. An ini file gets them as they are here, so use
  text like `"True"` if the game wants a capital.
- If the file isn't there, modset makes it. It has to be UTF-8 text.

See [who wins](sets.md#settings) if several packages set the same thing.

## Game section

| Key | Is |
|---|---|
| `steam` | its Steam app ID. Without one, players have to give a `game-path` |
| `exe-dir` | the folder in the game folder that has its program. [`%EXE_DIR%`](#paths) in other packages is this |

## Sets

A set is a mod in your `sets` folder, usually with only `[requires]`, `[platform.any]`, and
`[values.<name>.<file>]` for the mods in it. It can have a
[`launch.command`](sets.md#launch-options) in its `[platform.any]` too.

`[override]` has an entry for each package to change, by its address:

| Key | Is |
|---|---|
| `from` | another [address](#addresses) to get it from |
| `path` | a folder with its `modset.toml`, instead of `from` |
| `source` | another link for the archive in its `source.url`. The checksum has to match |
| `external` | `true` if you installed its files yourself |
| `platform` | which of its [platforms](#platforms) to use |
| `game-path` | where the game is, if not in Steam. Only for a game's package |

A relative `path` or `game-path` starts from the folder the set is in. These two lines are the same:

```toml
[override]
"github:someone/their-mod" = { external = true }
```

```toml
[override]
"github:someone/their-mod".external = true
```

[Overrides](sets.md#overrides) has an example of each. `plan` says if one isn't used by anything.

## Addresses

A package's name is where it is. There's no central list, and no version numbers.

| Address | Is |
|---|---|
| `github:owner/repo` | the newest release with `<repo>.zip`, `.7z` or `.tar.gz` |
| `github:owner/repo#package` | the newest release with `<package>.zip` and so on, for repos with several |
| `git+https://…/repo#folder` | the `modset.toml` in that folder of a git repo, as it is in the default branch. Without `#folder`, it's the one at the top. For [packages without files](#archives) |
| `https://…` | that archive or `modset.toml`, wherever it's hosted |
| `file:///…` | the same, on this computer, like `file:///home/me/mod.zip` or `file:///C:/mods/mod.zip` |
| `set:name` | your own set, in `sets/name.toml` |

- Drafts and pre-releases on GitHub don't count. The newest is by date, not by version.
- Capitals make no difference after `github:`. In the others, they do.
- Plain `http://` isn't allowed, nor is a `#` in a link.

## Paths

Paths use `/`, on Windows too. They're in the game folder, unless they start with one of these:

| Start | Is |
|---|---|
| `%EXE_DIR%/` | the folder with the game's program, which is `exe-dir` in the game's package |
| `%LOCALAPPDATA%/` | the player's local app data. For a Windows game on Linux, that's in its Proton prefix |

They can't have `..`, `\` or `:`, or go through a symlink. So a package can't put files anywhere else.

## Platforms

`any`, or one of these:

| | x64 | arm64 | x86 |
|---|---|---|---|
| Linux | `linux-x64` | `linux-arm64` | `linux-x86` |
| Windows | `windows-x64` | `windows-arm64` | `windows-x86` |
| macOS | `macos-x64` | `macos-arm64` | |

It's the build of the game that counts, not the computer. `any` is used if there's no section for that
build, or if modset can't tell which it is.

modset finds out from the first bytes of the game's programs. It looks in `exe-dir` first, then from
the top of the game folder down. If a folder has several, a macOS build comes before Linux, and Linux
before Windows.

## Archives

A zip, 7z or tar.gz. `modset.toml` is at the top, or in a folder at the top, and there's only one.
Anything outside that folder isn't part of the package. modset ignores files that aren't in `files`.

A tar.gz can't have links to other files among those it installs. Programs keep being executable on
Linux and macOS, if the archive says they are.

A package without files of its own needn't be in an archive, or in a release. Loaders that point at
someone else's download, games and modpacks are like that: only a `modset.toml`, which modset can read
from a git repo. That works with GitHub, GitLab, Codeberg and any other host whose server can send part
of a repo over `https://`. You don't need git.

## The lock

`<set>.lock`, next to the set, is written by modset. For every package it has:

| Key | Is |
|---|---|
| `name` | its address |
| `from` | where an override gets it from, if there is one |
| `release` | its GitHub release, if it's from one, for you to read |
| `url`, `sha256` | the exact download, and its checksum. For a git repo, `url` is the repo |
| `commit` | the commit, if it's from a git repo |

It also has the game it was for. Packages from a `path` and your own sets aren't in it.

`add` and `apply` keep to the lock, and only pick the newest for packages that aren't in it yet.
`update` picks them all again. `plan` never writes it.

A download that a package points at with `source` isn't in the lock, because its checksum is in the
package.

## What it keeps track of

For each game, modset has a file with what it did: the files it wrote with their checksums, the settings
it changed with their old values, the launch option it set or showed you, which set is applied, and the
game's Steam build at the time. They're in:

- `~/.local/state/modset/games` on Linux and macOS
- `%LOCALAPPDATA%\modset\games` on Windows

In the game folder, there's only what the mods have.

Don't delete these files. Without them, modset doesn't know which files are its own, and won't change or
remove them. They go away by themselves when there's nothing left to keep track of.
