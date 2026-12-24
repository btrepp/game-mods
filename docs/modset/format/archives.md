# Archives

A zip, 7z or tar.gz. `modset.toml` is at the top, or in a folder at the top, and there's only one.
Anything outside that folder isn't part of the package. modset ignores files that aren't in `files`.

A tar.gz can't have links to other files among those it installs. Programs keep being executable on
Linux and macOS, if the archive says they are.

A package without files of its own needn't be in an archive, or in a release. Loaders that point at
someone else's download, games and modpacks are like that: only a `modset.toml`, which modset can read
from a git repo. That works with GitHub, GitLab, Codeberg and any other host whose server can send part
of a repo over `https://`. You don't need git.
