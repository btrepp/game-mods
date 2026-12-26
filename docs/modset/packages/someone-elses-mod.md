# Someone else's mod

You don't have to rehost it. Write a `modset.toml` with a `source` that points at their download. This
example is REFramework:

1. Download the file. Use a link to one version, not one that always gives the latest.

2. Get its checksum.

   On Linux:

   ```sh
   sha256sum REFramework.zip
   ```

   On macOS:

   ```sh
   shasum -a 256 REFramework.zip
   ```

   In Windows PowerShell:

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

4. Write the `modset.toml`. REFramework's instructions say to put `dinput8.dll` in the game folder:

   ```toml
   description = "REFramework (nightly 01470), the script and plugin loader for RE Engine games."

   [in] # as it's for several games. For one, have game = "…" instead
   description = "the folder with the game's program"
   example = "."

   [requires]
   ini = "git+https://github.com/btrepp/game-mods#dist/mods/ini"

   [platform.windows-x64]
   source.url = "https://github.com/praydog/REFramework-nightly/releases/download/nightly-01470-dc8a6f97ff939b69c6605fb3d76cbfeb9b72d0fd/REFramework.zip"
   source.sha256 = "cf93daa78a48a03f2a2e88d33be1b665104983e692559b90b28dee65b31953bc"
   files."dinput8.dll" = "dinput8.dll"

   [settings.config]
   path = "re2_fw_config.txt"
   tool = "ini"
   ```

   To install everything in a folder of the archive:

   ```toml
   files."Their Mod 1.2" = "."
   ```

   To install the whole archive, use `files."." = "."`.

5. [Try it](try-it.md), with the `modset.toml` alone in a folder.

6. [Publish it](publish.md).

For a new version, change `url` and `sha256`, and check that `files` is still right.

## Downloads that need an account

For a mod on Nexus, point at the exact file:

```toml
source.url = "nxm://mechwarrior5mercenaries/mods/1009/files/13475"
```

[Where to find those numbers](../format/platform-sections.md#files-on-nexus).

For another site, give the address of the download's page, and say that a person has to get it:

```toml
source.url = "https://example.com/mods/song-timer"
source.interactive = true
```

Either way, players [download it in their browser](../sets/manual-downloads.md).
