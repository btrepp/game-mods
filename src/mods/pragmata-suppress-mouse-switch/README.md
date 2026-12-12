# pragmata-suppress-mouse-switch

Stops mouse input from switching PRAGMATA out of controller mode. You keep controller buttons,
prompts, and movement, and the camera still takes mouse movement, including while aiming down
sights. The main use is Steam Input **gyro → mouse**. Without this mod, the game flips between
controller and keyboard/mouse modes: prompts flicker, movement breaks with mixed input, and ADS
ignores the mouse.

**Game builds:** tested on Steam build 24543093 (see `mod.json`). The script hooks specific game
functions, so a game update can break it. `install.sh` refuses untested builds unless you pass
`--force`.

## Install (Linux / SteamOS)

1. Launch PRAGMATA once, then quit.
2. `./install.sh` downloads REFramework (pinned nightly, checksum-verified) and installs
   `reframework/autorun/pragmata_suppress_mouse_switch.lua`. It starts REFramework with its menu closed
   and adds the `dinput8` DLL override to the Proton prefix, so no launch option is needed.
3. Steam Input: the **Gamepad** template with **Gyro → Mouse**. (Our own layout, which adds
   trackpad hacking, is in this repo's `src/steam-input/pragmata/`.)

Uninstall: `./install.sh --uninstall`.

Windows: copy `dinput8.dll` from REFramework nightly and the `reframework/` folder into the
game folder.

**Note:** if REFramework's menu is open, it captures the mouse, and the gyro stops working
in game. Toggle the menu with Insert.

## How it works

See [FINDINGS.md](FINDINGS.md).
