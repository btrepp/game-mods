# pragmata-suppress-mouse-switch

Keeps PRAGMATA in controller mode when the mouse moves, so you can aim with gyro as a mouse. Without it, prompts flicker,
movement breaks, and aiming down sights ignores the mouse.

## Install

With [modset](https://btrepp.github.io/game-mods/):

```
modset add pragmata git+https://github.com/btrepp/game-mods#src/mods/pragmata-suppress-mouse-switch
modset apply pragmata
```

Use it with [pragmata-steam-input](../../../dist/mods/pragmata-steam-input/), or with Steam's Gamepad with Gyro to Mouse template.

- Gyro stops while REFramework's menu is open. Insert closes it.
- A game update can break it.

[How it works](FINDINGS.md)
