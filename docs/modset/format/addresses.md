# Addresses

| Address | Is |
|---|---|
| `git+https://…/repo#folder` | the package in that folder of a git repo, or at the top without `#folder` |
| `set:name` | your own set, in `sets/name.toml` |

- The newest version is what's in the repo's default branch.
- Capitals matter, even on hosts where they don't in a browser.
- Plain `http://` and `ssh://` aren't allowed.

Archives and other downloads don't have an address here. A package in git
[points at them](platform-sections.md), with their checksum.
