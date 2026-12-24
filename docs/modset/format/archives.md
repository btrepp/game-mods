# Archives

A zip, 7z or tar.gz with one `modset.toml`, at the top or in a folder at the top. modset only uses files
in the same folder as that, and only installs what's in `files`.

- Symlinks and hard links in a tar.gz can't be installed.
- Programs stay executable on Linux and macOS.

A package without files, like a game or a modpack, only needs a `modset.toml` in a git repo. GitHub, GitLab
and Codeberg work. SourceHut doesn't, because its server can't send part of a repo. You don't need git
installed.
