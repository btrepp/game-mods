# Making a package

A package is a `modset.toml` that says what goes where. It's either in an archive with the mod's
files, or on its own if the files are someone else's download. Put it online, and anyone can add it by
its address. An archive goes in a release, and a lone
`modset.toml` only has to be in a git repo. There's nowhere to register it.

- [A mod of your own](#a-mod-of-your-own)
- [Try it before you publish](#try-it-before-you-publish)
- [Publish it on GitHub](#publish-it-on-github)
- [Someone else's mod](#someone-elses-mod)
- [Building on someone else's mod](#building-on-someone-elses-mod)
- [A mod with several builds](#a-mod-with-several-builds)
- [A mod loader](#a-mod-loader)
- [A game](#a-game)
- [A modpack](#a-modpack)

The [format reference](format.md) has every key.

## A mod of your own

Say you've made a BepInEx plugin for STAGE TOUR, `SongTimer.dll`. Put it in a folder with a
`modset.toml`:

```
song-timer/
  modset.toml
  SongTimer.dll
```

```toml
description = "Shows how long is left in a song."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires] # a name to use in this file = where it is
bepinex = "git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp"

[platform.any]
# path in the package = path in the game folder
files."SongTimer.dll" = "BepInEx/plugins/song-timer/SongTimer.dll"

[settings.config] # a settings file, by any name
path = "BepInEx/config/song-timer.cfg"
format = "ini"

[values.self.config.Display] # values in that
Corner = "top-left"

[values.bepinex.config.Logging] # and in the loader's
UnityLogListening = false
```

- `game` is the address of a package that describes the game. The [catalogue](catalogue.md#games) has
  some, and you can [make one](#a-game).
- `[requires]` is what your mod needs to work, like its loader. The
  [catalogue](catalogue.md#mods) has some loaders.
- `[platform.any]` says that it works with every build of the game. Every mod has to say which builds
  it's for. Use `any` for scripts, settings, textures, most .NET mods and anything else that isn't
  tied to a build.
- `files` is only what's listed. A folder brings everything in it. Give a file its full new name, not
  only the folder.
- `[settings.<file>]` is for a file that players or other mods may want to set something in.
- `[values]` is only for what the mod can't work without. Leave the rest to the player.
- Leave out either if there's nothing.

A mod that only changes settings has no `files`, but still needs the empty `[platform.any]`. See
[mw5-clans-console-mode](https://github.com/btrepp/game-mods/blob/main/src/mods/mw5-clans-console-mode/modset.toml).

## Try it before you publish

Make a set by hand, which uses your folder in place of the address the package will have. Save this as
`song-timer-test.toml` [with your sets](sets.md#where-sets-are):

```toml
description = "Trying out song-timer."

[requires]
song-timer = "github:someone/song-timer"

[platform.any]

[override]
"github:someone/song-timer" = { path = "/home/me/song-timer" }
```

```
modset plan song-timer-test
modset apply song-timer-test
```

After you change something in the folder, apply again. When you're done, `modset unapply
song-timer-test`.

Write the file yourself instead of using `modset add`, which looks the address up straight away and
wouldn't find it. For a game or a loader that you haven't published either, add an override for each.

To test the archive itself, use `from` instead of `path`, with a `file:///` link:

```toml
description = "Trying out song-timer's zip."

[requires]
song-timer = "github:someone/song-timer"

[platform.any]

[override]
"github:someone/song-timer" = { from = "file:///home/me/song-timer.zip" }
```

The lock keeps the zip's checksum, so run `modset update song-timer-test` after you make a new one.

## Publish it on GitHub

1. Make the archive, a zip, 7z or tar.gz. `modset.toml` goes at the top of it, or in its one folder.
   In the `song-timer` folder, on Linux or macOS:

   ```sh
   zip -r ../song-timer.zip .
   ```

   Or on Windows:

   ```powershell
   tar -a -cf ..\song-timer.zip modset.toml SongTimer.dll
   ```

2. Name it after your repo: `song-timer.zip` for `github.com/someone/song-timer`.
3. Add it to a release in your repo, on GitHub's page or with its command-line tool:

   ```sh
   gh release create v1 ../song-timer.zip --repo someone/song-timer
   ```

4. On your page, tell people how to install it:

   ```
   modset add stage-tour github:someone/song-timer
   modset apply stage-tour
   ```

For an update, make another release. modset takes the newest one that has the file. Drafts and
pre-releases don't count, so you can use those for testing.

If a repo has several packages, name each file after its package. `big-notes.zip` in a release of
`someone/song-mods` is `github:someone/song-mods#big-notes`. They can be in one release or in separate
ones.

It doesn't have to be GitHub. Any `https://` link straight to the archive is an address as well. A
package without files can be in a git repo on any host.

## Someone else's mod

You don't have to repack or rehost it. Write only a `modset.toml`, with a `source` that points at
their download. This makes one for REFramework, which is also
[in the catalogue](catalogue.md#reframework):

1. Download the file, from a link that will keep giving the same one. A release's own link does; one
   that always gives the latest doesn't.

2. Get its checksum.

   On Linux:

   ```sh
   sha256sum REFramework.zip
   ```

   On macOS:

   ```sh
   shasum -a 256 REFramework.zip
   ```

   In Windows PowerShell, where it also has to be made lower case:

   ```powershell
   (Get-FileHash REFramework.zip).Hash.ToLower()
   ```

3. See what's in it.

   On Linux:

   ```sh
   unzip -l REFramework.zip   # a zip
   tar -tzf mod.tar.gz        # a tar.gz
   7z l mod.7z                # a 7z
   ```

   On macOS and Windows, `tar -tf` lists zips as well.

   This one has:

   ```
   dinput8.dll
   reframework_revision.txt
   ```

4. Work out `files` from that and the mod's own instructions. They say to put `dinput8.dll` in the
   game folder, so that's all it needs:

   ```toml
   description = "REFramework (nightly 01470), the script and plugin loader for RE Engine games."

   [platform.windows-x64]
   source.url = "https://github.com/praydog/REFramework-nightly/releases/download/nightly-01470-dc8a6f97ff939b69c6605fb3d76cbfeb9b72d0fd/REFramework.zip"
   source.sha256 = "cf93daa78a48a03f2a2e88d33be1b665104983e692559b90b28dee65b31953bc"
   files."dinput8.dll" = "dinput8.dll"

   [settings.config]
   path = "re2_fw_config.txt"
   format = "ini"
   ```

   If everything is in a folder in the archive, that's part of the path. To install all of
   `Their Mod 1.2/` into the game folder:

   ```toml
   files."Their Mod 1.2" = "."
   ```

   If the archive is already laid out like the game folder, it's `files."." = "."`.

5. [Try it](#try-it-before-you-publish), with the `modset.toml` alone in a folder.

6. Commit it to a git repo, in a folder of its own. That's all, there's no release to make. Its address
   is that folder, like `git+https://github.com/someone/song-mods#reframework`.

Proton has to be told to use a DLL like that one, but modset sees to it: see
[platform sections](format.md#platform-sections).

When the mod has a new version, change `url` and `sha256`, check `files` again, and commit that.

If their download needs an account, like on Nexus, give the `source.page` it's on instead of a
`source.url`. Players [get the file themselves](sets.md#a-download-that-needs-an-account) then.

## Building on someone else's mod

If a mod is nearly what you want, you don't have to fork it, or share its files. Wrap it in one of your
own, which requires it and has only what's different. If you write programs, it's the decorator pattern.

```toml
description = "big-notes, but bigger, and working on the newest version."
game = "git+https://github.com/btrepp/game-mods#src/mods/stage-tour"

[requires]
big-notes = "github:someone/song-mods#big-notes"

[platform.any]
files."extra-notes.png" = "BepInEx/plugins/big-notes/extra-notes.png" # add a file
patches."BepInEx/plugins/big-notes/BigNotes.dll" = "BigNotes.bps" # change one of its files

[values.big-notes.config.Display] # change its settings
Size = 3
```

People add yours, and get theirs with it. Your values win over the ones it comes with. When their mod
has an update, `modset update` gets that too, and yours still goes on top. Somebody else can wrap yours in
the same way, and a player's set has the last word over all of them.

### Patches

The patch is a BPS file, which works for any kind of file. [Flips](https://github.com/Alcaro/Flips) makes
one from the file before and after:

```sh
flips --create --bps BigNotes.dll BigNotes.fixed.dll BigNotes.bps
```

A patch is only for the exact file that it was made from. If big-notes has an update that changes that
file, modset says that the patch is for another version, and changes nothing. Then make a new patch, or
leave it out if they've fixed it.

A file can only be patched by one mod. modset doesn't patch the game's own files, or those of a mod that
the player [installed themselves](sets.md#something-you-installed-yourself).

## A mod with several builds

If a mod has compiled code, each build of the game needs its own files. Give each a section:

```toml
description = "Smoother frame pacing."
game = "github:someone/their-game"

[platform.linux-x64]
launch.command = "./pacing.sh %command%"
files."linux/pacing.sh" = "pacing.sh"
files."linux/libpacing.so" = "libpacing.so"

[platform.windows-x64]
files."windows/winmm.dll" = "winmm.dll"
```

It goes by the game's build, not the computer. A Windows game on Proton gets `windows-x64`.

Only one section is used. If there's an `any` as well, it's for builds without a section of their own,
and nothing in it is added to theirs. If there's nothing for a player's build, modset says so instead
of installing.

Each section can have its own `source`, like [bepinex-il2cpp](https://github.com/btrepp/game-mods/blob/main/src/mods/bepinex-il2cpp/modset.toml)
does. The files all come from there then, not from your package.

## A mod loader

A loader is a mod like any other, that other mods require. Two things tend to be different:

- If it works with several games, it has no `game`. The mods that require it say which.
- If the loader goes next to the game's program instead of at the top of its folder, use
  `%EXE_DIR%`. The game's package says where that is, so one loader works for all of them.

[ue4ss](https://github.com/btrepp/game-mods/blob/main/src/mods/ue4ss/modset.toml) does both:

```toml
description = "UE4SS 4.0.0, the Lua mod loader for Unreal games, without its sample mods."

[platform.windows-x64]
source.url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip"
source.sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45"
files."dwmapi.dll" = "%EXE_DIR%/dwmapi.dll"
files."ue4ss/UE4SS.dll" = "%EXE_DIR%/ue4ss/UE4SS.dll"
files."ue4ss/UE4SS-settings.ini" = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
files."ue4ss/LICENSE" = "%EXE_DIR%/ue4ss/LICENSE"

[settings.config]
path = "%EXE_DIR%/ue4ss/UE4SS-settings.ini"
format = "ini"
```

`[settings.config]` lets mods set values in its settings file by name, without knowing where it is.

A game gets one copy of each package, shared by the mods that require it. That goes by address, so
use the address other mods use for a loader if there is one. Two addresses are two packages, and
modset stops if both install the same file.

## A game

A game's package only describes the game:

```toml
description = "MechWarrior 5: Clans"

[game]
steam = 2000890
exe-dir = "MW5Clans/Binaries/Win64"

[settings.engine]
path = "%LOCALAPPDATA%/MW5Clans/Saved/Config/Windows/Engine.ini"
format = "ini"
```

- `steam` is the number in the address of its Steam store page.
- `exe-dir` is the folder its program is in, which `%EXE_DIR%` stands for. Leave it out if that's the
  top of the game folder and no mod uses `%EXE_DIR%`.
- `[settings.<file>]` is for each of its settings files that mods may want to set something in, with a
  name for each.

It's a package so that this is in one place, and not in every mod for the game. It's also how modset
knows that two mods are for the same game: they name the same package. So before you make one, look
for one in the [catalogue](catalogue.md#games) or in other mods for that game.

If there isn't one, commit it to your mod's repo, for example as `their-game/modset.toml`. Mods then
have `game = "git+https://github.com/someone/song-mods#their-game"`. Nobody adds a game to a set. It comes with the
mods.

## A modpack

A modpack is a mod that requires others and has no files of its own. A set of yours is one already, so if
you have one that works, it's nearly done:

```toml
description = "Clans with a controller: gyro aim and the game's own actions in Steam."
game = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans"

[requires]
input = "github:btrepp/game-mods#mw5-clans-steam-input"
console = "git+https://github.com/btrepp/game-mods#src/mods/mw5-clans-console-mode"

[platform.any]

[values.game.engine.SystemSettings]
"r.MotionBlurQuality" = 0
```

- `game` is only there for `[values.game]`. Without that, leave it out: the mods say which game it is.
- Take out any `set:` addresses. They'd mean the other player's sets, not yours.
- Leave out `[override]`, which only counts in the set that's applied.

Commit it to a repo as `clans-pack/modset.toml`, and tell people its address, like `git+https://github.com/someone/song-mods#clans-pack`. When
you change it, they get that with `modset update`.
