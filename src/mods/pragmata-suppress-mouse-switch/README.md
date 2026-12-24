# pragmata-suppress-mouse-switch

Stops mouse input from switching PRAGMATA out of controller mode. You keep controller buttons,
prompts, and movement, and the camera still takes mouse movement, including while aiming down
sights. The main use is Steam Input **gyro → mouse**. Without this mod, the game flips between
controller and keyboard/mouse modes: prompts flicker, movement breaks with mixed input, and ADS
ignores the mouse.

**Game builds:** tested on Steam build 24543093. The script hooks specific game
functions, so a game update can break it.

## Install (Linux / SteamOS)

With [modset](../../apps/modset/README.md), quit the game and run:

```
modset add pragmata github:btrepp/game-mods#pragmata-suppress-mouse-switch
modset apply pragmata
```

Or [do the same by hand](https://btrepp.github.io/game-mods/by-hand/pragmata-suppress-mouse-switch.html). Those steps are also in
`INSTALL.md` in the zip.

If you installed an older version with its `install.sh`, run that with `--uninstall` first.

In Steam Input use the **Gamepad** template with **Gyro → Mouse**.

**Note:** if REFramework's menu is open, it captures the mouse, and the gyro stops working
in game. Toggle the menu with Insert.

## How it works

See [FINDINGS.md](FINDINGS.md).
