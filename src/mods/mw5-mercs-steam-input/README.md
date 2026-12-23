# mw5-mercs-steam-input

Native Steam Input for **MechWarrior 5: Mercenaries** (Steam, Linux / SteamOS via Proton).
The game itself only reads an Xbox pad (XInput). This mod gives it a Steam Input action
set of its own, like a game with built-in support:

- every game control is a named Steam action, including the keyboard-only ones (fire
  groups 5-6, heat override, MASC, night vision, ECM, power, free look, arm lock,
  throttle steps, ...): bind them to grips, trackpads or anything else in Steam's editor;
- gyro aim feeds the game's own mouse-look, so the game stays in controller mode (Xbox
  prompts, pad HUD) while you aim with gyro;
- two action sets, switched with the game: **Piloting** (in the cockpit) and **Menu**
  (front end, hangar, pause).

Works with any controller Steam supports. The default layout is made for the Steam
Controller; on other pads, place the extra actions yourself.

## Install

With [modset](../../apps/modset/README.md), add it to `~/.config/modset/games/mw5-mercs.toml`, then
quit the game and run `modset apply`:

```toml
[mods]
"github:btrepp/game-mods#mw5-mercs-steam-input" = true
```

If you installed it with the script before, run `./install.sh --uninstall` first.

Or with the script, game closed, from a release zip (or `nix build .#mw5-mercs-steam-input`):

```
./install.sh              # bridge DLL, Steam action manifest + layout, UE4SS + state script
./install.sh --uninstall  # remove it all again
```

It refuses game builds it wasn't tested on (modset.toml); `--force` tries anyway.
In Steam, pick the layout "MechWarrior 5: Mercenaries (game-mods)" if it isn't already.

## Default layout (Steam Controller)

| Input | Piloting |
|---|---|
| Left stick | Throttle / turn |
| Right stick | Torso / aim |
| Gyro (thumb on right stick or pad, or on A/B/X/Y) | Aim |
| LT / RT / LB / RB | Fire groups 1 / 2 / 3 / 4 |
| A / B / X / Y | Full stop, interact / close command panel / cycle zoom / center legs |
| L3 / R3 | Jump jets / target nearest at crosshair |
| D-pad | Command panel |
| Upper grips | Previous / next hostile target |
| Lower grips | Toggle view (left) / night vision (right) |
| Right pad (4-way click) | Free look (hold) / arm lock (hold) / center torso / clear target |
| Left pad (touch menu, 3x3) | Night vision, toggle view, objectives / override, MASC, ECM / power, arm lock, throttle decay |

The pad buttons match the game's own gamepad defaults.

### In VR

Steam's touch menu labels aren't drawn in a headset, so while UEVR runs in the game the
bridge switches on a VR layer (`PilotingVR`) that only changes what needs the screen.
A hold is half a second (power: 0.8 s) and replaces the tap:

| Input | Tap / hold |
|---|---|
| Left pad (4-way click) | Objectives / MASC / ECM / arm lock (up / right / down / left) |
| View | Battle grid / recenter VR (F9, UEVR) |
| Lower left grip | Toggle view / power up or shut down |
| Lower right grip | Night vision / Ares menu (F8, MechWarriorVR) |
| D-pad up / down | Command panel / throttle decay, heat override |
| D-pad right / left | Command panel / next, previous lancemate (`.` `,`, MechWarriorVR) |

Everything else is the default layout. Layouts saved before this layer existed don't have
it: pick the layout "MechWarrior 5: Mercenaries (game-mods)" again.

## How it works

The same steam-input-bridge as the MW5 Clans mod, installed as `xinput1_3.dll` (the name
this game imports) with a Proton DLL override. A UE4SS script tells it the game mode
and where the game's input bindings live; the bridge calls the game's own handlers
for keyboard-only actions. Details: [FINDINGS.md](FINDINGS.md).
