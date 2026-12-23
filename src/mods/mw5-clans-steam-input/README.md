# MechWarrior 5: Clans: native Steam Input

Makes MechWarrior 5: Clans a **native Steam Input game**: Steam's controller settings show the game's own
actions (Jump, Fire, ...) in an action set, and a default layout is ready out of the box,
with gyro aiming.

How: a small replacement `xinput1_4.dll` ([steam-input-bridge](../../apps/steam-input-bridge/))
reads Steam's actions. The pad's controls reach the game as Xbox buttons and sticks; the
rest (gyro aim, fire groups 3/4/6, center torso, throttle presets, ...) call the game's own
input handlers directly, so they need no keyboard or mouse and the prompts stay on gamepad.

## Install (Linux / SteamOS)

With [modset](../../apps/modset/README.md), add it to `~/.config/modset/games/mw5-clans.toml`, then
quit the game and run `modset apply`:

```toml
[mods]
"github:btrepp/game-mods#mw5-clans-steam-input" = true
```

If you installed it with the script before, run `./install.sh --uninstall` first.

Or with the script, from a release zip:

```
./install.sh             # game closed
./install.sh --uninstall
```

Works with the Steam Controller, Steam Deck, or any pad Steam Input is enabled for (for Xbox
or generic pads, turn Steam Input on in the game's Properties → Controller).

**Gyro aim:** in the cockpit (Piloting set), gyro aims as mouse while your thumb rests on the
right stick or right pad (Steam's default). Install [mw5-clans-console-mode](../mw5-clans-console-mode/)
too: without it, every gyro movement flips the game's prompts to keyboard and back.
[verified with a virtual Steam Controller: torso follows gyro; prompts stay gamepad with
console mode, flip without it]

**If you had your own layout for this game** (made before the mod), Steam keeps using it, and
it sends Xbox buttons the game no longer listens to. In the game's controller settings, pick the
mod's layout (it shows as the official/developer layout) instead.

## Action sets follow the game

Steam switches the action set with what the game is doing, so each mode can have its own
bindings (and gyro, labels, ...) in Steam's controller settings:

| game mode | action set |
|---|---|
| cockpit | Piloting |
| command wheel open | Radial |
| battle grid | Battlegrid |
| menus, pause, cinematics | Menu |

The mode comes from the game's own state (a small [UE4SS](https://github.com/UE4SS-RE/RE-UE4SS)
script, `SteamInputState`, that install.sh sets up), not from tracking buttons, so it can't
drift out of sync. install.sh downloads a pinned UE4SS release and turns off the UE4SS hooks
that crash this game. If you already have UE4SS installed, it is left alone (see FINDINGS.md).

## Default controls

The defaults match the game's own gamepad controls in every set.

| Piloting | pad |
|---|---|
| Throttle / Torso | left / right stick |
| Fire group 1 / 2 | RT / LT |
| Jump jets / Back-cancel / Full stop / Center legs | A / B / X / Y |
| Fire group 5 / Weapon swap | LB / RB |
| Target nearest / Cycle zoom | L3 / R3 |
| Command wheel / Toggle view / Scan / Edit weapon groups | D-pad ↑ → ↓ ← |
| Pause menu / Battle grid | Start / Back |
| Gyro aim (torso) | gyro, while the right thumb touches the stick or pad, or holds A/B/X/Y |
| Fire groups 3 / 4 / 6 | hold a lower back grip (or RB): RT / LT / LB fire 3 / 4 / 6 |
| Previous / Next hostile target | back grips, upper left / right |
| Free look (hold) / Center torso / Arm lock (hold) / Clear target | right trackpad click ↑ → ↓ ← (4-way) |
| Heat override, MASC, Night vision / ECM, Power, Objectives / Throttle full, 50%, Arm lock | left trackpad: 3×3 touch menu (rest a thumb to see it, click) |
| Fire groups 3 / 4 / 6 directly, MASC (hold), friendly target, zoom in/out, HUD, throttle decay, formation speed, throttle 10–90% | unbound: place in Steam |

| Radial | pad |
|---|---|
| Select / Throttle | right / left stick |
| Confirm / Back / Close | RT / B / D-pad ↑ |

| Battlegrid | pad |
|---|---|
| Camera / Cursor | left / right stick |
| Zoom out / in | LT / RT |
| Select-attack-move / Close / Legend | A / B / Y |
| Air strike / Pause | LB / RB |
| Hold fire / Form on me | L3 / R3 |
| Lance slots 1-4 | D-pad ↑ → ↓ ← |
| Back to cockpit | Back |

Menu is the plain pad (Navigate, Confirm A, Back B, tabs LB/RB, ...).

Why it's laid out this way (Steam Controller): the triggers, bumpers and face buttons keep
the game's own pad layout. The back grips get only controls that are harmless if squeezed
by accident in a tense moment (the weapon group switch and target cycling), never
anything that fires, costs heat or moves the aim. The right trackpad is under the aiming
thumb, so its clicks keep gyro aim on; the left one lifts the driving thumb (throttle
stays set), so it holds the occasional controls.

Every game control the bridge can call is a Steam action. The Xbox buttons do what they do
in the game's own pad mode; the keyboard-only controls go on the back grips and trackpads by
usefulness (targeting, fire groups, heat, MASC first; throttle presets and HUD last). Lance
orders (F1–F5), switch mech, air strike and cancel orders can't be called yet: use the
command wheel / battle grid.

Pause (Start), Back (B), Battle grid (Back) and Command wheel (D-pad ↑) are one Steam action
each, shared by the sets they appear in: rebinding one moves it everywhere.

Change anything in Steam's controller settings for the game; it edits the game's actions,
not keys. The sets come from `controller_config.py` (edit it and rerun to regenerate
`controller_config/`).

**Tested:** with a virtual Steam Controller, gyro turns the torso through the game's
mouse-look handler at about 1:1 (10° of controller turn → 11° of torso), pitch the right
way up, and the upper-left grip centers the torso. With a virtual pad, the sets switch with the game (menus → cinematic →
cockpit → wheel → battle grid → pause and back), and each set's buttons work in its mode.
Night vision (bound only on release in the game) and Throttle 50% work through the bridge,
and the shared actions fire in every set. The trackpad defaults (touch menu included) show in Steam's layout
view but are untested (the virtual controller's trackpad doesn't reach Steam yet). Not yet playtested by hand.
