# Launch options

Some mods need a Steam launch option. modset works out which one, and `apply` offers to set it:

```
  Steam launch option to set: ./run_bepinex.sh %command%
  Restart Steam now to do that? If not, you can set it yourself. [y/N]
```

If you say yes, it closes Steam, changes that one option and starts Steam again. If you say no, it
shows what to paste into the game's Properties in Steam. Either way, `modset plan` says when it's right.
When you take the mods out, `unapply` offers to clear it, or reminds you to.

To always do the same, make a file `config.toml` in the `modset` folder that has your `sets` folder:

```toml
launch-options = "restart"
```

| Value | Does |
|---|---|
| `"ask"` | asks each time there's something to change. This is what it does without the file |
| `"restart"` | restarts Steam without asking |
| `"paste"` | only shows what to paste |
| `"debug"` | changes it in the running Steam, without a restart. See below |

It doesn't restart Steam while a game is running, in SteamOS's Game Mode, or if Steam is from Flatpak.
Then it shows what to paste instead. It also does that if you run it from a script with `"ask"`.

Steam keeps launch options in `userdata/<you>/config/localconfig.vdf`. modset keeps a copy from before
its last change next to it, as `localconfig.vdf.modset-backup`. If more than one person uses Steam on
the computer, it changes the option for whoever logged in last.

It never replaces an option that you set yourself, unless your set has one that does both:

```toml
description = "Random songs, with MangoHud."

[requires]
random-song = "github:btrepp/game-mods#stage-tour-random-song"

[platform.any]
launch.command = "mangohud ./run_bepinex.sh %command%"
```

On Proton, modset puts the `WINEDLLOVERRIDES` that the mods need in front, so leave it out of yours.

## Without a restart

`"debug"` uses Steam's debug interface. That's off until you create an empty file called
`.cef-enable-remote-debugging` in Steam's folder and restart Steam. On Linux:

```sh
touch ~/.local/share/Steam/.cef-enable-remote-debugging
```

**While it's on, any program on the computer can control Steam.** Delete the file and restart Steam
to turn it off.
