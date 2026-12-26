# pragmata-steam-input

Native Steam Input for PRAGMATA: Steam's controller settings show the game's own actions, like Jump and Fire, and the
default layout has gyro aim.

## Install

Start the game once first, so that it has its settings. Then, with [modset](https://btrepp.github.io/game-mods/):

```
modset add pragmata git+https://github.com/btrepp/game-mods#dist/mods/pragmata-steam-input
modset add pragmata git+https://github.com/btrepp/game-mods#src/mods/pragmata-suppress-mouse-switch
modset apply pragmata
```

The [second one](../../../src/mods/pragmata-suppress-mouse-switch/) keeps the game in controller mode while you aim with
gyro.

- Works with any controller that Steam Input is on for. For Xbox and generic pads, turn that on in the game's Properties >
  Controller.
- If you already had a layout of your own for the game, pick the mod's in Steam's controller settings. The old one's buttons don't
  work any more.
- If you remove gyro from the layout, Steam can't add it back. Pick the mod's layout again.

## Controls

| Action | Pad |
|---|---|
| Move / Camera | left / right stick |
| Aim / Fire | LT / RT |
| Jump / Item / Reload / Interact | A / B / X / Y |
| Partner / Dodge | LB / RB |
| Sprint / Auto-hack | L3 / R3 |
| Main gadget / Sub-gadget 1-3 | D-pad ↑ / → ↓ ← |
| Pause / View | Menu / View |

Change any of them in Steam's controller settings.
