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

## In a git repo

Commit the folder with the `modset.toml` and its files. Players get what's in the default branch, so push
to update it. GitHub, GitLab and Codeberg work. SourceHut doesn't, as its server can't send part of a repo.

This suits scripts, settings and other small files. It doesn't work with Git LFS, or files over 64 MB.

## In a GitHub release

Put the folder in a zip, 7z or tar.gz, named after your repo. In the `song-timer` folder, on Linux or macOS:

```sh
zip -r ../song-timer.zip .
gh release create v1 ../song-timer.zip --repo someone/song-timer
```

Or on Windows:

```powershell
tar -a -cf ..\song-timer.zip modset.toml SongTimer.dll
gh release create v1 ..\song-timer.zip --repo someone/song-timer
```

You can also make the release on GitHub's website. To update it, make another. modset uses the newest one
that has the file, and skips drafts and pre-releases.

For several packages in one repo, name each file after its package. `big-notes.zip` in a release of
`someone/song-mods` is `github:someone/song-mods#big-notes`.

## On any other host

Upload the same archive anywhere with an `https://` link. To update it, replace the file at that link.
