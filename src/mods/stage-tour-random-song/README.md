# stage-tour-random-song

Press **Select** in STAGE TOUR's song list to jump to a random song. It only moves the
highlight: you still pick the song yourself. On a PlayStation guitar Select is the **Share**
button.

- Picks from the songs listed now, so search and filters count.
- It's a shuffle: no song repeats until every listed song has come up. It starts over each
  time the song list opens, and when the number of listed songs, the search text or the sort
  order changes.
- Never starts a song; doesn't touch scores, saves or the network.

For the **native Linux build**. Don't switch the game to Proton for this.

## Install

1. `./install.sh` adds BepInEx 6 (build 793, checksum-verified) next to the game.
2. In Steam, set the game's launch option to `./run_bepinex.sh %command%`.
3. Start the game once and quit. The first start takes longer: BepInEx downloads Unity's base
   libraries and generates its interop files.
4. `./build.sh GAME_DIR` compiles `RandomSong.dll` (needs nix or a .NET 8 SDK; on another
   machine, copy over the game's `dotnet/` and `BepInEx/`).
5. `./install.sh` again installs the plugin.

Change the button in `BepInEx/config/stage-tour-random-song.cfg`.

## Uninstall

Quit the game, clear the launch option, then `./install.sh --uninstall`. Add `--all` to
remove BepInEx too (and any other plugins in it). No original game files are changed.
