# MechWarrior 5: Clans: native Steam Input

Makes MechWarrior 5: Clans a **native Steam Input game**: Steam's controller settings show the game's own
actions (Jump, Fire, ...) in an action set, and a default layout is ready out of the box,
with gyro aiming as mouse. The game itself still sees an ordinary Xbox pad.

How: a small replacement `xinput1_4.dll` ([steam-input-bridge](../../apps/steam-input-bridge/))
reads Steam's actions and hands them to the game as Xbox buttons and sticks.

## Install (Linux / SteamOS)

```
./install.sh             # game closed
./install.sh --uninstall
```

Works with the Steam Controller, Steam Deck, or any pad Steam Input is enabled for (for Xbox
or generic pads, turn Steam Input on in the game's Properties → Controller).

**Gyro aim:** the default layout sends gyro as mouse. Install [mw5-clans-console-mode](../mw5-clans-console-mode/) too so the game
doesn't flip between controller and mouse modes.

**If you had your own layout for this game** (made before the mod), Steam keeps using it, and
it sends Xbox buttons the game no longer listens to. In the game's controller settings, pick the
mod's layout (it shows as the official/developer layout) instead.

## Default controls

| Steam action | pad |
|---|---|
| Throttle / Torso | left / right stick |
| Fire group 1 / 2 | RT / LT |
| Jump jets / Cancel / Stop / Center legs | A / B / X / Y |
| Fire group 5 / Weapon swap | LB / RB |
| Target nearest / Cycle zoom | L3 / R3 |
| Radial menu / Toggle view / Scan / Edit weapon groups | D-pad ↑ → ↓ ← |
| Menu / Battle grid | Start / Back |

Change anything in Steam's controller settings for the game; it edits the game's actions,
not keys.

**Tested:** Steam Input → game input verified with a virtual pad (buttons arrive, menus
respond). Not yet playtested by hand.
