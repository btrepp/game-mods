# Addresses

| Address | Is |
|---|---|
| `github:owner/repo` | the newest release with `<repo>.zip`, `.7z` or `.tar.gz` |
| `github:owner/repo#package` | the newest release with `<package>.zip` and so on, for repos with several |
| `git+https://…/repo#folder` | the `modset.toml` in that folder of a git repo's default branch, or at the top without `#folder`. For [packages without files](archives.md) |
| `https://…` | that archive or `modset.toml`, wherever it's hosted |
| `file:///…` | the same, on this computer, like `file:///home/me/mod.zip` or `file:///C:/mods/mod.zip` |
| `set:name` | your own set, in `sets/name.toml` |

- The newest release is by date. Drafts and pre-releases don't count.
- Capitals only matter outside `github:` addresses.
- Plain `http://` isn't allowed, nor is a `#` in a link.
