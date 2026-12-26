# Publish it

Commit the folder with the `modset.toml` and its files to a git repo, and push. GitHub, GitLab and Codeberg work.
SourceHut doesn't, as its server can't send part of a repo.

Players get what's in the default branch, so push again to update it.

Tell them how to install it, by its [address](../format/addresses.md):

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

To move on only one of them, name it: `modset lock song-timer git+https://github.com/btrepp/game-mods#dist/mods/ini`. The others stay as they are,
like one whose newest version doesn't work with yours.

## Big files and builds

Scripts, settings and other small files can be in the repo, next to the `modset.toml`. Git LFS and files over 64 MB
don't work.

Put anything you build, like a DLL, in a zip somewhere with an `https://` link, like a GitHub release. Point at it with a
[`source`](../format/platform-sections.md), like at [someone else's](someone-elses-mod.md). Use a new link for each
version, so that people can still go back to the old ones. That's how
[ours](https://github.com/btrepp/game-mods/tree/main/dist/mods) work.
