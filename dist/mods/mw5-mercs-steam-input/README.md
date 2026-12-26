# mw5-mercs-steam-input

Native Steam Input for MechWarrior 5: Mercenaries: Steam's controller settings show the game's own actions, even ones that
only had a key. The default layout has gyro aim, and the game stays in controller mode while you use it.

## Install

Start the game once first, so that it has its settings. Then, with [modset](https://btrepp.github.io/game-mods/):

```
modset add mw5-mercs git+https://github.com/btrepp/game-mods#dist/mods/mw5-mercs-steam-input
modset apply mw5-mercs
```

- Works with any controller that Steam Input is on for. For Xbox and generic pads, turn that on in the game's Properties >
  Controller.
- If you already had a layout of your own for the game, pick the mod's in Steam's controller settings. The old one's buttons don't
  work any more. The mod's is "MechWarrior 5: Mercenaries (game-mods)".

## Controls

The layout is made for the Steam Controller. On other pads, place the extra actions yourself. Menus use the plain pad.

| Piloting | Pad |
|---|---|
| Throttle and turn / Torso | left / right stick |
| Gyro aim | touch the right stick or pad, or hold A/B/X/Y |
| Fire group 1 / 2 / 3 / 4 | LT / RT / LB / RB |
| Full stop / Interact, close command panel / Cycle zoom / Center legs | A / B / X / Y |
| Jump jets / Target nearest | L3 / R3 |
| Command panel | D-pad |
| Previous / Next hostile target | upper grips |
| Toggle view / Night vision | left / right lower grip |
| Free look (hold) / Arm lock (hold) / Center torso / Clear target | click the right pad ↑ → ↓ ← |
| Night vision, toggle view, objectives / override, MASC, ECM / power, arm lock, throttle decay | left pad: a 3×3 menu |

### In VR

Steam's menus don't show in a headset, so these change while UEVR runs. Hold for half a second, or 0.8 for power.

| Pad | Tap | Hold |
|---|---|---|
| Left pad ↑ → ↓ ← | Objectives / MASC / ECM / arm lock | |
| View | Battle grid | Recenter VR |
| Left lower grip | Toggle view | Power |
| Right lower grip | Night vision | MechWarriorVR's menu |
| D-pad ↑ / ↓ | Command panel | Throttle decay / heat override |
| D-pad → / ← | Command panel | Next / previous lancemate |

[How it works](../../../src/mods/mw5-mercs-steam-input/FINDINGS.md)
