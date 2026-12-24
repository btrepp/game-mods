# Publish it on GitHub

1. Make the archive, a zip, 7z or tar.gz. `modset.toml` goes at the top of it, or in its one folder.
   In the `song-timer` folder, on Linux or macOS:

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

4. On your page, tell people how to install it:

   ```
   modset add stage-tour github:someone/song-timer
   modset apply stage-tour
   ```

For an update, make another release. modset takes the newest one that has the file. Drafts and
pre-releases don't count, so you can use those for testing.

If a repo has several packages, name each file after its package. `big-notes.zip` in a release of
`someone/song-mods` is `github:someone/song-mods#big-notes`. They can be in one release or in separate
ones.

It doesn't have to be GitHub. Any `https://` link straight to the archive is an address as well. A
package without files can be in a git repo on any host.
