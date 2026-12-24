# stage-tour-random-song

Press **Select** in STAGE TOUR's song list to jump to a random song. It only moves the
highlight: you still pick the song yourself. On a PlayStation guitar Select is the **Share**
button.

- Picks from the songs listed now, so search and filters count.
- It's a shuffle: no song repeats until every listed song has come up. It starts over each
  time the song list opens, and when the number of listed songs, the search text or the sort
  order changes.
- Never starts a song; doesn't touch scores, saves or the network.

Made for the **native Linux build**, so don't switch the game to Proton for this. The mod is plain
.NET, so it should also work on Windows, but nobody has tried.

## Install

With [modset](../../apps/modset/README.md), add it to `~/.config/modset/games/stage-tour.toml`, then
quit the game and run `modset apply`:

```toml
[mods]
"github:btrepp/game-mods#stage-tour-random-song" = true
```

If you installed it with the script before, run `./install.sh --uninstall --all` first.

Or with the script:

1. Get the zip from the releases page (or `nix build .#stage-tour-random-song`), quit the
   game and run `./install.sh`. It adds BepInEx 6 (build 793, checksum-verified) and the mod.
2. In Steam, set the game's launch option to `./run_bepinex.sh %command%`.

The first start takes longer: BepInEx downloads Unity's base libraries and generates its
interop files.

Change the button in `BepInEx/config/stage-tour-random-song.cfg`.

## Uninstall

With modset, set it to `false` and apply. With the script: quit the game, clear the launch
option, then `./install.sh --uninstall`. Add `--all` to remove BepInEx too (and any other
plugins in it). No original game files are changed.
