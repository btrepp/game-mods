# The lock

modset writes `<set>.lock` next to the set. For every package it has:

| Key | Is |
|---|---|
| `name` | its address |
| `from` | where an override gets it from, if any |
| `release` | its GitHub release, if any |
| `url`, `sha256` | the exact download, and its checksum. For a git repo, `url` is the repo |
| `commit` | the commit, if it's from a git repo |

It also has the game. It doesn't have packages from a `path`, your own sets, or `source` downloads, whose
checksums are in their packages.

`add` and `apply` only pick versions for packages that aren't in it yet. `update` picks them all again.
`plan` never writes it.

If a git repo has a new commit but the package's own folder is the same, `update` leaves that one as it is.

When `update` changes the lock, the old one is kept in `old-locks/<set>/`, next to the
`sets` folder. [`undo`](../sets/updating.md#going-back) puts it back, and lists what you went back from in
`undone.lock` there.
