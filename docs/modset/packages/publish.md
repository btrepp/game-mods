# Publish it

Any package can go in any of these places. Players add it by the [address](../format/addresses.md):

| Where | Address |
|---|---|
| a folder in a git repo | `git+https://gitlab.com/someone/mods#song-timer` |
| a GitHub release | `github:someone/song-timer` |
| any other web host | `https://my.host/song-timer.zip` |

Then tell them how to install it:

```
modset add stage-tour git+https://gitlab.com/someone/mods#song-timer
modset apply stage-tour
```

## Lock its versions

Write down which versions of others your package works with, like of its loader and game:

```
modset lock song-timer
```

That's the folder with the `modset.toml`. It makes a `modset.lock` there, with the newest version of what you require, and
the versions that those were made with in turn. Publish it with the rest. Everyone who installs your package gets those,
until you run it again. Try your package with them first.

To move on only one of them, name it: `modset lock song-timer git+https://github.com/btrepp/game-mods#src/mods/ini`. The others stay as they are,
like one whose newest version doesn't work with yours.

A single `modset.toml` at a link has no place for a lock,
so it can't require anything or have a `game`.

## In a git repo

Commit the folder with the `modset.toml` and its files. Players get what's in the default branch, so push
to update it. GitHub, GitLab and Codeberg work. SourceHut doesn't, as its server can't send part of a repo.

This suits scripts, settings and other small files. It doesn't work with Git LFS, or files over 64 MB.

If you have something to build, like a DLL, put only that in a release, and point at it with a
[`source`](../format/platform-sections.md), like at [someone else's](someone-elses-mod.md). The `modset.toml` can then
change without a new build. That's how [ours](https://github.com/btrepp/game-mods/tree/main/src/mods) work.

## In a GitHub release

Put the folder in a zip, 7z or tar.gz, named after your repo. In the `song-timer` folder, on Linux or macOS:

```sh
zip -r ../song-timer.zip .
gh release create v1 ../song-timer.zip --repo someone/song-timer
```

Or on Windows:

```powershell
tar -a -cf ..\song-timer.zip modset.toml modset.lock SongTimer.dll
gh release create v1 ..\song-timer.zip --repo someone/song-timer
```

You can also make the release on GitHub's website. To update it, make another. modset uses the newest one
that has the file, and skips drafts and pre-releases.

For several packages in one repo, name each file after its package. `big-notes.zip` in a release of
`someone/song-mods` is `github:someone/song-mods#big-notes`.

## On any other host

Upload the same archive anywhere with an `https://` link. To update it, replace the file at that link.
