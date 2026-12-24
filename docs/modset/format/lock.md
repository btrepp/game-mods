# The lock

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
