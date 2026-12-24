# PRAGMATA: native Steam Input

Makes PRAGMATA a **native Steam Input game**: Steam's controller settings show the game's own
actions (Jump, Fire, ...) in an action set, and a default layout is ready out of the box,
with gyro aiming as mouse. The game itself still sees an ordinary Xbox pad.

How: a small replacement `xinput1_4.dll` ([steam-input-bridge](../../apps/steam-input-bridge/))
reads Steam's actions and hands them to the game as Xbox buttons and sticks.

## Install (Linux / SteamOS)

With [modset](../../apps/modset/README.md), quit the game and run:

```
modset add pragmata github:btrepp/game-mods#pragmata-steam-input
modset apply pragmata
```

Or [do the same by hand](https://btrepp.github.io/game-mods/by-hand/pragmata-steam-input.html). Those steps are also in
`INSTALL.md` in the zip.

If you installed an older version with its `install.sh`, run that with `--uninstall` first.

Works with the Steam Controller, Steam Deck, or any pad Steam Input is enabled for (for Xbox
or generic pads, turn Steam Input on in the game's Properties → Controller).

**Gyro aim:** the default layout sends gyro as mouse. Install [pragmata-suppress-mouse-switch](../pragmata-suppress-mouse-switch/) too so the game
doesn't flip between controller and mouse modes. Steam's editor can't add gyro → mouse back
once you remove it: the game has no mouse action, so the gyro menu only offers its actions.
To get it back, pick the mod's layout again (below).

**If you had your own layout for this game** (made before the mod), Steam keeps using it, and
it sends Xbox buttons the game no longer listens to. In the game's controller settings, pick the
mod's layout (it shows as the official/developer layout) instead.

## Default controls

| Steam action | pad |
|---|---|
| Move / Camera | left / right stick |
| Aim / Fire | LT / RT |
| Jump / Item / Reload / Interact | A / B / X / Y |
| Partner / Dodge | LB / RB |
| Sprint / Auto-hack | L3 / R3 |
| Main gadget / Sub-gadget 1-3 | D-pad ↑ / → ↓ ← |
| Pause / View | Menu / View |

Change anything in Steam's controller settings for the game; it edits the game's actions,
not keys.

**Tested:** Steam Input → game input verified with a virtual pad (buttons arrive, menus
respond). Not yet playtested by hand.
