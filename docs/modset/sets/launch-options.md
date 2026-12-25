# Launch options

On Linux, Steam has to start games through modset, or they won't have [their mods](where-files-go.md). `apply`
offers to set the launch option for that:

```
  Steam launch option to set: /home/me/.local/bin/modset launch %command%
  Restart Steam now to do that? If not, you can set it yourself. [y/N]
```

It's the same for every game and set, so you only do this once for each game. If you say no, it shows what to
paste into the game's Properties in Steam. `unapply` offers to clear it again. If you move or delete modset while it's
set, the game won't start.

If mods are [copied](where-files-go.md#copying-instead), only some need a launch option. Then it's the mod's own,
like `./run_bepinex.sh %command%`.

To always do the same, put this in `config.toml`, next to your `sets` folder:

```toml
launch-options = "restart"
```

| Value | Does |
|---|---|
| `"ask"` | asks each time. The default |
| `"restart"` | restarts Steam without asking |
| `"paste"` | only shows what to paste |
| `"debug"` | changes it [without a restart](#without-a-restart) |

It only shows what to paste while a game is running, in SteamOS's Game Mode, or if Steam is from Flatpak.

Steam keeps launch options in `userdata/<you>/config/localconfig.vdf`. modset leaves a backup next to it,
`localconfig.vdf.modset-backup`. With several Steam accounts, it changes the one that logged in last.

If you already set an option yourself, it asks before replacing that. To keep both, put the whole command in your
set. This one has what the mod needs, and MangoHud:

```toml
description = "Random songs, with MangoHud."
game = "git+https://github.com/btrepp/game-mods#src/games/stage-tour"

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
launch.command = "mangohud ./run_bepinex.sh %command%"
```

On Proton, modset adds the `WINEDLLOVERRIDES` that the mods need, so leave that out.

## Commands from mods

Some mods start the game with a command of their own. It can run anything on your computer, so `plan` shows it, and
`apply` asks if you trust it. It asks again if the command changes.

It can't ask in a script, or when you pick a set as a game starts. Apply the set in a terminal first, or put the
command in your set as above. modset doesn't ask about your own.

## Without a restart

`"debug"` uses Steam's debug interface. To turn that on, create this file and restart Steam:

```sh
touch ~/.local/share/Steam/.cef-enable-remote-debugging
```

**While it's on, any program on the computer can control Steam.** To turn it off, delete
the file and restart Steam.
