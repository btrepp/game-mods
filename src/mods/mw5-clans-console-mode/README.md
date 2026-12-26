# mw5-clans-console-mode

Keeps MechWarrior 5: Clans in controller mode when the mouse moves, so you can aim with gyro as a mouse. Without it, prompts
flicker and inputs drop. It turns on a setting of the game's own, which also gives you the console throttle controls.

## Install

Start the game once first, so that it has its settings. Then, with [modset](https://btrepp.github.io/game-mods/):

```
modset add mw5-clans git+https://github.com/btrepp/game-mods#src/mods/mw5-clans-console-mode
modset apply mw5-clans
```

Use it with [mw5-clans-steam-input](../../../dist/mods/mw5-clans-steam-input/), or with Steam's Gamepad with Gyro to Mouse template.

[How it works](FINDINGS.md)
