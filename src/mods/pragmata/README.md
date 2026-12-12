# PRAGMATA: controller + gyro aim

Play with controller buttons and prompts, and aim with Steam Input **gyro → mouse**, including
while aiming down sights. Without this, the game switches between controller and
keyboard/mouse modes: prompts flicker, movement breaks in mixed input, and ADS ignores the gyro.

## Install (Linux / SteamOS)

1. Launch PRAGMATA once, then quit.
2. `./install.sh` downloads REFramework (pinned nightly, checksum-verified) and installs
   `reframework/autorun/pragmata_gamepad_mode.lua`. It starts REFramework with its menu closed
   and adds the `dinput8` DLL override to the Proton prefix, so no launch option is needed.
3. Steam Input: the **Gamepad** template with **Gyro → Mouse**. Optionally use
   `steam-input/pragmata-gamepad-gyro-hacking.vdf`, which also makes the right trackpad a touch
   D-pad sending Y/X/A/B, for hacking while aiming.

Uninstall: `./install.sh --uninstall`.

Windows: copy `dinput8.dll` from REFramework nightly and the `reframework/` folder into the
game folder.

**Note:** if REFramework's menu is open, it captures the mouse, and the gyro stops working
in game. Toggle the menu with Insert.

## How it works

See [FINDINGS.md](FINDINGS.md).
