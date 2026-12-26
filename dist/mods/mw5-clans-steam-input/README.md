# mw5-clans-steam-input

Native Steam Input for MechWarrior 5: Clans: Steam's controller settings show the game's own actions, even ones that only
had a key, and the default layout has gyro aim.

## Install

Start the game once first, so that it has its settings. Then, with [modset](https://btrepp.github.io/game-mods/):

```
modset add mw5-clans git+https://github.com/btrepp/game-mods#dist/mods/mw5-clans-steam-input
modset add mw5-clans git+https://github.com/btrepp/game-mods#src/mods/mw5-clans-console-mode
modset apply mw5-clans
```

The [second one](../../../src/mods/mw5-clans-console-mode/) keeps the prompts on controller while you aim with gyro.

- Works with any controller that Steam Input is on for. For Xbox and generic pads, turn that on in the game's Properties >
  Controller.
- If you already had a layout of your own for the game, pick the mod's in Steam's controller settings. The old one's buttons don't
  work any more.

## Controls

The layout is made for the Steam Controller. On other pads, place the extra actions yourself. Steam switches between these
sets as you play, and menus use the plain pad.

| Piloting | Pad |
|---|---|
| Throttle / Torso | left / right stick |
| Gyro aim | touch the right stick or pad, or hold A/B/X/Y |
| Fire group 1 / 2 / 5 | RT / LT / LB |
| Fire group 3 / 4 / 6 | the same, while you hold RB or a lower grip |
| Jump jets / Back / Full stop / Center legs | A / B / X / Y |
| Target nearest / Cycle zoom | L3 / R3 |
| Previous / Next hostile target | upper grips |
| Command wheel / Toggle view / Scan / Edit weapon groups | D-pad ↑ → ↓ ← |
| Free look (hold) / Center torso / Arm lock (hold) / Clear target | click the right pad ↑ → ↓ ← |
| Heat override, MASC, night vision / ECM, power, objectives / full throttle, 50%, arm lock | left pad: a 3×3 menu |
| Pause / Battle grid | Menu / View |

| Command wheel | Pad |
|---|---|
| Select / Throttle | right / left stick |
| Confirm / Back / Close | RT / B / D-pad ↑ |

| Battle grid | Pad |
|---|---|
| Camera / Cursor | left / right stick |
| Zoom out / in | LT / RT |
| Select, attack or move / Close / Legend | A / B / Y |
| Air strike / Pause | LB / RB |
| Hold fire / Form on me | L3 / R3 |
| Lance slots 1-4 | D-pad ↑ → ↓ ← |
| Back to the cockpit | View |

Change any of them in Steam's controller settings. More actions are there to place, like throttle steps, zoom and the HUD.
Direct lance orders (F1-F5) aren't: use the command wheel or the battle grid.

[How it works](../../../src/mods/mw5-clans-steam-input/FINDINGS.md)
