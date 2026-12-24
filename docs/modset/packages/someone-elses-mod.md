# Someone else's mod

You don't have to repack or rehost it. Write only a `modset.toml`, with a `source` that points at
their download. This makes one for REFramework, which is also
[in the catalogue](../catalogue/README.md):

1. Download the file, from a link that will keep giving the same one. A release's own link does; one
   that always gives the latest doesn't.

2. Get its checksum.

   On Linux:

   ```sh
   sha256sum REFramework.zip
   ```

   On macOS:

   ```sh
   shasum -a 256 REFramework.zip
   ```

   In Windows PowerShell, where it also has to be made lower case:

   ```powershell
   (Get-FileHash REFramework.zip).Hash.ToLower()
   ```

3. See what's in it.

   On Linux:

   ```sh
   unzip -l REFramework.zip   # a zip
   tar -tzf mod.tar.gz        # a tar.gz
   7z l mod.7z                # a 7z
   ```

   On macOS and Windows, `tar -tf` lists zips as well.

   This one has:

   ```
   dinput8.dll
   reframework_revision.txt
   ```

4. Work out `files` from that and the mod's own instructions. They say to put `dinput8.dll` in the
   game folder, so that's all it needs:

   ```toml
   description = "REFramework (nightly 01470), the script and plugin loader for RE Engine games."

   [platform.windows-x64]
   source.url = "https://github.com/praydog/REFramework-nightly/releases/download/nightly-01470-dc8a6f97ff939b69c6605fb3d76cbfeb9b72d0fd/REFramework.zip"
   source.sha256 = "cf93daa78a48a03f2a2e88d33be1b665104983e692559b90b28dee65b31953bc"
   files."dinput8.dll" = "dinput8.dll"

   [settings.config]
   path = "re2_fw_config.txt"
   format = "ini"
   ```

   If everything is in a folder in the archive, that's part of the path. To install all of
   `Their Mod 1.2/` into the game folder:

   ```toml
   files."Their Mod 1.2" = "."
   ```

   If the archive is already laid out like the game folder, it's `files."." = "."`.

5. [Try it](try-it.md), with the `modset.toml` alone in a folder.

6. Commit it to a git repo, in a folder of its own. That's all, there's no release to make. Its address
   is that folder, like `git+https://github.com/someone/song-mods#reframework`.

Proton has to be told to use a DLL like that one, but modset sees to it: see
[platform sections](../format/platform-sections.md).

When the mod has a new version, change `url` and `sha256`, check `files` again, and commit that.

If their download needs an account, like on Nexus, give the `source.page` it's on instead of a
`source.url`. Players [get the file themselves](../overrides/account-downloads.md) then.
