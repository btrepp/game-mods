# Archives

A zip, 7z or tar.gz with a `modset.toml` or `game.toml`, at the top or in a folder at the top. modset only uses files
in the same folder as that, and only installs what's in `files`.

- Symlinks and hard links in a tar.gz can't be installed.
- Programs stay executable on Linux and macOS.

An `https://` link can also go straight to a `modset.toml` or `game.toml`, if the package has no files of its own.
