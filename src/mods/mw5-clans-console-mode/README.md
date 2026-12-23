# mw5-clans-console-mode

Gyro-to-mouse aiming with a Steam Controller (or any Steam Input gyro), without the prompt
flickering and dropped inputs.

**Why it flickers:** the game tracks one input type (keyboard+mouse or gamepad). Gyro-to-mouse
sends mouse movement while you use the sticks and buttons, so the type flips back and forth,
swapping glyphs and dropping input.

**The fix:** the game ships a developer setting, `MW.ShowAsConsole`, that forces the input type
to gamepad (see [FINDINGS.md](FINDINGS.md)). With it set to 1, you keep controller glyphs,
gyro-to-mouse still aims, and you get the console (throttle) control scheme.

**Game builds:** tested on Steam build 21801410 (see `modset.toml`). It's a config setting, so
`install.sh` only warns on other builds.

## Install

Launch the game once.

With [modset](../../apps/modset/README.md), add it to `~/.config/modset/games/mw5-clans.toml`, then
quit the game and run `modset apply`:

```toml
[mods]
"github:btrepp/game-mods#mw5-clans-console-mode" = true
```

If you installed it with the script before, run `./install.sh 0` first.

Or without modset:

- **Linux / SteamOS:** `./install.sh` (`./install.sh 0` undoes it). It finds the game's Proton
  prefix in any Steam library.
- **Windows:** add these two lines to
  `%LOCALAPPDATA%\MW5Clans\Saved\Config\Windows\Engine.ini`:
  ```
  [SystemSettings]
  MW.ShowAsConsole=1
  ```

Controller: the default Steam Input layout plus **Gyro → Mouse**. Nothing else needs remapping.

## Ideas

- A Steam Workshop mod (official Clans mod editor): a Blueprint that runs
  `MW.ShowAsConsole 1` at startup, so it's one click for anyone.
