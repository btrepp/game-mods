# Addresses

A package's name is where it is. There's no central list, and no version numbers.

| Address | Is |
|---|---|
| `github:owner/repo` | the newest release with `<repo>.zip`, `.7z` or `.tar.gz` |
| `github:owner/repo#package` | the newest release with `<package>.zip` and so on, for repos with several |
| `git+https://…/repo#folder` | the `modset.toml` in that folder of a git repo, as it is in the default branch. Without `#folder`, it's the one at the top. For [packages without files](archives.md) |
| `https://…` | that archive or `modset.toml`, wherever it's hosted |
| `file:///…` | the same, on this computer, like `file:///home/me/mod.zip` or `file:///C:/mods/mod.zip` |
| `set:name` | your own set, in `sets/name.toml` |

- Drafts and pre-releases on GitHub don't count. The newest is by date, not by version.
- Capitals make no difference after `github:`. In the others, they do.
- Plain `http://` isn't allowed, nor is a `#` in a link.
