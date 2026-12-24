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

With [modset](../../apps/modset/README.md), quit the game and run:

```
modset add stage-tour github:btrepp/game-mods#stage-tour-random-song
modset apply stage-tour
```

Or [do the same by hand](https://btrepp.github.io/game-mods/by-hand/stage-tour-random-song.html). Those steps are also in
`INSTALL.md` in the zip.

If you installed an older version with its `install.sh`, run that with `--uninstall --all` first.

The first start takes longer: BepInEx downloads Unity's base libraries and generates its
interop files.

Change the button in `BepInEx/config/stage-tour-random-song.cfg`.

## Uninstall

`modset unapply stage-tour`, or see the end of the steps by hand. No original game files are changed.
