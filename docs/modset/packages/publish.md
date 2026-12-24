# Publish it on GitHub

1. Make a zip, 7z or tar.gz with `modset.toml` at the top. In the `song-timer` folder, on Linux or
   macOS:

   ```sh
   zip -r ../song-timer.zip .
   ```

   Or on Windows:

   ```powershell
   tar -a -cf ..\song-timer.zip modset.toml SongTimer.dll
   ```

2. Name it after your repo: `song-timer.zip` for `github.com/someone/song-timer`.
3. Add it to a release in your repo, on GitHub's page or with its command-line tool:

   ```sh
   gh release create v1 ../song-timer.zip --repo someone/song-timer
   ```

4. Tell people how to install it:

   ```
   modset add stage-tour github:someone/song-timer
   modset apply stage-tour
   ```

To update it, make another release. modset uses the newest one that has the file, and skips drafts and
pre-releases.

For several packages in one repo, name each file after its package. `big-notes.zip` in a release of
`someone/song-mods` is `github:someone/song-mods#big-notes`.

If you don't use GitHub, any `https://` link to the archive works as an address.
