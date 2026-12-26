# steam-input-layout

Makes the files that a Steam Input mod needs from one table, `steam-input.toml`:

- the action manifest, which is what Steam calls the game's actions
- a default layout, with gyro aim
- `xinput_bridge.txt`, which says what [steam-input-bridge](../steam-input-bridge/) does with each action

```toml
app = 3357650 # the game's number on Steam
name = "PRAGMATA"
description = "Default controls as game actions; gyro aims as mouse"
layout = "pragmata_gamepad.vdf"
version = "0.1"
revision = 2
gyro-mouse = ["Gameplay"]

[sets.Gameplay]
Move = { pad = "LS", title = "Move" }
Jump = { pad = "A", title = "Jump / Confirm", on = ["right-grip"] }
```

## A new game

1. Make `dist/mods/<game>-steam-input/` with a `modset.toml`, and `src/mods/<game>-steam-input/` with a `steam-input.toml`
   and this `default.nix`. `dll` is the one
   that the game loads, `xinput1_4.dll` or `xinput1_3.dll`:

   ```nix
   { steam-input-mod }: steam-input-mod { name = "<game>-steam-input"; src = ./.; dll = "xinput1_4.dll"; }
   ```

2. `git add` it and run `nix build .#<game>-steam-input`. `result/` has it all, to
   [try](../../../docs/modset/packages/try-it.md).

To see only the files, run `nix run .#steam-input-layout -- steam-input.toml some-folder`.

## At the top

| Key | Is |
|---|---|
| `app`, `name`, `description` | the game's number and name, and what Steam says about the layout |
| `layout` | what to call the layout's file |
| `version` | of the actions, as `"major.minor"` |
| `layout-version` | the same, if the layout's is different |
| `revision` | of the layout. Raise it when that changes |
| `prefix` | goes before every action's name, if the game would mix them up with its own |
| `gyro-mouse` | sets where gyro moves the mouse, in games without an action for that |
| `[states]` | which set goes with each word that a script in the game writes. Only with several sets |

## Actions

Each `[sets.<name>]` has the actions for one part of the game. The first is the default. An action has a `title`, and one
of these:

| Key | Does |
|---|---|
| `pad = "A"` | what that does on an Xbox pad: `A B X Y LB RB LT RT L3 R3 LS RS START BACK DUP DDOWN DLEFT DRIGHT` |
| `game = "ToggleMap"` | the game's own action of that name, even if a pad doesn't have it. Unreal only |
| `mouse = ["X", "Y"]`, `scale = [0.025, -0.025]` | moves two axes of the game like a mouse. Gyro does this one. Unreal only |

`on` puts a button's action on more inputs. A `game` action isn't on any without it, and is there for players to place.

- grips: `left-grip`, `right-grip`, `left-grip-upper`, `right-grip-upper`
- a trackpad that clicks 4 ways: `left-pad-up`, `left-pad-down`, `left-pad-left`, `left-pad-right`, and `right-pad-…`
- or a trackpad as a menu on the screen: `left-pad-1` to `left-pad-9`, from the top left
- any button of an Xbox pad

The same action can be in several sets, if it says the same in each.

## In VR

`[vr]` changes some inputs of one set while UEVR is in the game. An input can do one thing when you press it, and another
when you hold it, for half a second or `hold-ms`. Either can be a key of the keyboard:

```toml
[vr]
layer = "PilotingVR"
title = "Piloting in VR"
over = "Piloting"

[vr.inputs]
BACK = { press = "BattleGrid", hold = { key = "F9", title = "Recenter VR" } }
```

[mw5-mercs-steam-input](../../mods/mw5-mercs-steam-input/steam-input.toml) has all of this.
