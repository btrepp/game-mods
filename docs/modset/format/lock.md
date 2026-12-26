# Locks

A lock has the exact commit of everything that a set or a mod needs. modset writes them, so don't change one by hand.
For every package it has:

| Key | Is |
|---|---|
| `name` | its address |
| `from` | where an override gets it from, if any |
| `date` | when that version was committed |
| `commit` | the commit |

## Of a set

It's `<set>.lock`, next to the set. It also has where the game is. It doesn't have packages from a
`path`, or your own sets. The checksums of downloads are in the packages that use them.

`add` and `apply` only pick versions for packages that aren't in it yet. `update` picks them all again.
`plan` never writes it.

If the repo has a new commit but the package's own folder is the same, `update` leaves that one as it is.

When `update` changes the lock, the old one is kept in `old-locks/<set>/`, next to the
`sets` folder. [`undo`](../sets/updating.md#going-back) puts it back, and lists what you went back from in
`undone.lock` there. [`bisect`](../sets/updating.md#finding-what-broke-it) keeps how far it is in `bisect.json`.

## In a mod

It's `modset.lock`, next to the `modset.toml` or `game.toml`, and has what the mod was made and tried with. Whoever
installs the mod gets those versions. The author makes it with [`modset lock`](../packages/publish.md#lock-its-versions).

A mod that requires others or has a `game` has to have one. It's the same as a set's lock, but without the game.

Which version you get of a mod:

1. The one that [your set says](../sets/updating.md#one-mods-version), with `at`.
2. The newest, if your set or another set in it lists the mod.
3. The one in the lock of whatever needs it. If two do, and one of them needs the other, the outer one's counts. That's
   how a modpack decides for all that's in it.
4. If that still leaves two versions, the newer one: the one whose commit comes after the other's in git, or if neither
   does, the one with the later date. `plan` and `apply` say so, and you can pick another with `at`.
