# Steam Input layouts: a reference

How Steam Input layout files (`controller_mappings` VDF) are built, written so a person or an
LLM can author one from a description ("gamepad, gyro aim only while L2 is held, trackpad
sends face buttons") and apply it live with [`steam-input`](../src/apps/steam-input/).

Facts are tagged with how we know them:

- **[verified]**: done live against a Dec 2026 Steam client (SteamOS, 2026 Steam Controller).
- **[seen]**: present in Valve's 54 built-in templates (`<Steam>/controller_base/templates/`)
  or in real layouts.
- **[exists]**: the name is in Steam's native code (`steamclient.so`), but its meaning is
  inferred.
- **[unverified]**: expected syntax that hasn't been confirmed yet.

## Where layouts live, and applying one live

- **The autosave file** [verified]: a game's working copy for one controller is
  `<Steam>/steamapps/common/Steam Controller Configs/<accountid>/config/<appid>/<controller-serial>.vdf`,
  and its URL is `autosave://<that path>`. Other URLs Steam uses: `usercloud://<appid>/<serial>`
  (a synced personal layout) and `game://<file>.vdf` (an official layout from the game's own
  manifest). [seen]
- **Live apply** [verified]: write that file, then `steam-input reload APPID`. Re-selecting
  the same URL makes Steam re-read it. No restart is needed.
- **Only Steam's own files** [verified]: Steam ignores `autosave://` URLs for files it didn't
  create. Other layout URLs are `template://<file>.vdf` (Valve's templates) and
  `workshop://…` (community or personal layouts).
- **Templates per controller** [seen]: Valve ships no templates specific to the 2026 Steam
  Controller. Its layouts derive from the Steam Deck ones (`controller_neptune_*`), so
  `progenitor` reads `template://controller_neptune_gamepad_joystick.vdf`.

## File anatomy

```
"controller_mappings"
{
    "version"          "3"
    "revision"         "3"
    "title"            "…"            "#Title" in an autosave = use localization below
    "description"      "…"
    "progenitor"       "template://controller_neptune_gamepad_joystick.vdf"
    "controller_type"  "controller_triton"   (2026 Steam Controller; Deck is controller_neptune)
    "localization"     { "english" { "title" "…" "description" "…" } … }
    "group"            { … }          one per input source configuration, repeated
    "preset"           { … }          an action set: which groups each source uses
    "action_layers"    { … }          optional overlays on a preset
    "settings"         { "left_trackpad_mode" "0" "right_trackpad_mode" "0" }
}
```

Keys repeat (many `"group"` blocks, several `"Full_Press"` blocks), so a parser must keep
duplicate keys in order. Don't build a dict. [seen]

## Groups: a source mode plus its inputs

```
"group"
{
    "id"        "2"             referenced by presets
    "mode"      "dpad"          the source mode (table below)
    "inputs"    { "<input>" { "activators" { "<Activator>" { "bindings" {…} "settings" {…} } }
                              "disabled_activators" { } } }
    "settings"  { "requires_click" "0" }    mode settings
}
```

### Source modes and their inputs

| mode | inputs | typical use | notes |
|---|---|---|---|
| `four_buttons` | `button_a/b/x/y` | face buttons | [seen] |
| `dpad` | `dpad_north/south/east/west`, `click` | D-pad, or a trackpad/stick as 4 directions | `requires_click "0"` = trigger on touch [verified] |
| `switches` | `button_escape`, `button_menu`, `left_bumper`, `right_bumper`, `button_back_left/right[_upper]`, `button_capture`, `always_on_action` | bumpers, menu, back grips | [seen] |
| `trigger` | `click` (full pull), `edge` | analog triggers | `output_trigger "1"/"2"` = left/right analog [seen] |
| `joystick_move` | `click` | act as a gamepad stick | `output_joystick "1"/"2"` = left/right, `deadzone_inner_radius` [seen] |
| `joystick_mouse` | `click` | stick moves the mouse | `sensitivity`, `curve_exponent` [seen] |
| `joystick_camera` | `click` | camera with joystick output | [seen] |
| `absolute_mouse` | `click` | trackpad as a mouse | `sensitivity`, `rotation`, `doubetap_max_duration` (Valve's spelling) [seen] |
| `mouse_joystick` | `click` | trackpad acting as a joystick | [seen] |
| `flickstick` | `click` | flick stick (point and snap) | many `flickstick_*` settings [seen] |
| `scrollwheel` | `scroll_clockwise/counterclockwise` | circular scroll | `scroll_angle`, `scroll_friction`, `scroll_invert` [seen] |
| `single_button` | `click`, `touch` | one action per source | [seen] |
| `gyro_to_mouse` | none | gyro as mouse | the setup for mouse-aim games [seen] |
| `gyro_to_joystick` | | gyro as a stick deflection | `gyro_to_joystick_*` [exists] |
| `radial_menu`, `touch_menu` | `touch_menu_button_0…20` | on-screen menus | `touch_menu_*` [exists] |
| `mouse_region` | | trackpad maps to a screen region | [exists] |
| `2dscroll`, `trackball` | | scrolling and trackball variants | [exists] |

### Activators: how an input fires

| activator | fires | settings [seen] |
|---|---|---|
| `Full_Press` | normal press (default) | `haptic_intensity`, `hold_repeats`, `repeat_rate`, `delay_start`, `interruptable` |
| `Soft_Press` | partial pull, on triggers/pressure inputs | `haptic_intensity` |
| `Long_Press` | after a hold | `haptic_intensity`, `hold_repeats`, `repeat_rate` |
| `Double_Press` | double tap | |
| `release` | on release | |
| `start_press`, `chord`, `analog` | on press start; with a chord button; analog output | [exists] |

An input can have several activators, e.g. `Full_Press` and `Long_Press` with different
bindings. Each activator's `bindings` can hold several `"binding"` lines, all fired together.

### Binding commands

Format: `"binding"  "<command args>, <friendly name>, <icon>"`. The last two are usually
empty, giving `"xinput_button A, , "`. [seen]

| command | args | example |
|---|---|---|
| `xinput_button` | `A B X Y`, `DPAD_UP/DOWN/LEFT/RIGHT`, `JOYSTICK_LEFT/RIGHT` (stick clicks), `SELECT`, `START`, `TRIGGER_LEFT/RIGHT`, `shoulder_left/right` | `xinput_button Y, , ` [verified] |
| `key_press` | key names: `W`, `SPACE`, `ESCAPE`, `LEFT_SHIFT`, `LEFT_ALT`, `1`, `UP_ARROW`… | `key_press LEFT_SHIFT, , ` [seen] |
| `mouse_button` | `LEFT RIGHT MIDDLE BACK FORWARD` | [seen] |
| `mouse_wheel` | `SCROLL_UP SCROLL_DOWN` | [seen] |
| `controller_action` | `SHOW_KEYBOARD`, `SCREENSHOT`, `camera_reset 180`, `hold_layer <preset> 0 0`, `add_layer …`, `remove_layer …`, `empty_sub_command` | `controller_action hold_layer 2 0 0, , ` [seen] |
| `game_action` | `<set> <action>`, only for games using the Steam Input API | [exists] |
| `mode_shift` | `<source> <group id>` (temporarily use another group) | [unverified] |

## Presets: which group each source uses

```
"preset"
{
    "id"    "0"
    "name"  "Default"
    "group_source_bindings"
    {
        "0"   "button_diamond active"     group 0 drives the face buttons
        "2"   "right_trackpad active"
        "6"   "right_trackpad inactive"   kept but unused: alternatives the UI remembers
        "15"  "gyro active"
    }
}
```

- **Sources** [seen]: `button_diamond`, `dpad`, `switch`, `joystick`, `right_joystick`,
  `left_trackpad`, `right_trackpad`, `center_trackpad`, `left_trigger`, `right_trigger`,
  `gyro`.
- **One active group per source per preset** [seen]. Keep the `inactive` lines. They're
  harmless, and the UI uses them as history.
- **Action layers** [seen] sit on top of a preset:
  `"action_layers" { "Preset_1000002" { "title" "Hacking D-Pad" "legacy_set" "1" "set_layer" "1" "parent_set_name" "Default" } }`,
  plus a matching `"preset"` with that name listing only the sources it overrides. A button
  holds it with `controller_action hold_layer <preset id> 0 0`.
- **Mode shift** [seen, Deadlock]: entries like `"<id>" "<source> active modeshift"`, triggered
  by a `mode_shift` binding.

## Gyro

The gyro is a source (`gyro`) with its own group, usually `gyro_to_mouse` [seen]. Its
settings come from the native code [exists]. They're tunable in the UI, and these are the
ones that matter:

| setting | meaning |
|---|---|
| `gyro_button` | the "gyro enable button": when it's held or touched, gyro is on (`12` in `controller_ps5_gamepad_mouse_gyro` [seen]; absent = always on, as in the Deck gyro template) |
| `gyro_button_invert` | invert it: gyro on, held button turns it off |
| `gyro_ratchet_button_mask`, `gyro_ratchet_button_requireany_or_all` | bitmask of buttons that ratchet or enable gyro (`140737488355328` = bit 47 in our layout [seen]; which button that is isn't decoded yet) |
| `gyro_sensitivity_scale`, `gyro_natural_sensitivity`, `gyro_vertical_horizontal_ratio` | speed, and the vertical/horizontal balance |
| `gyro_axis`, `gyro_yaw_scale`, `gyro_roll_scale`, `gyro_to_2d_conversion_style` | yaw, roll, or both for turning (the UI's "Gyro Turning Axis") |
| `gyro_speed_deadzone`, `gyro_precision_speed`, `gyro_filter_smoothness` | jitter control: deadzone, slow-speed precision, smoothing |
| `invert_x`, `invert_y` | axis inversion |

**Mouse-aim games with gyro → mouse:** many games switch the whole game between "gamepad" and
"keyboard/mouse" mode on any mouse input. Gyro → mouse then flickers prompts or drops input.
That's a game problem; see `src/mods/` for per-game fixes (MechWarrior 5: Clans, PRAGMATA).

## Game actions (native Steam Input API)

Games that use the Steam Input API ship an **action manifest**, and layouts bind game
actions instead of buttons. Steam's layout editor and overlay then show the game's action
names ("Proceed / End Turn") instead of A/B/X/Y, per action set (context). Slay the Spire 2
is the worked example here [seen, build 26655341].

- **Where the manifest lives:** `<game>/controller_config/game_actions_<appid>.vdf`. The
  game's code never calls `SetInputActionManifestFilePath`, so **Steam itself loads this
  file**. The game only calls `GetActionSetHandle`, `GetDigitalActionHandle`,
  `GetAnalogActionHandle`, `ActivateActionSet`, and `GetGlyphSVGForActionOrigin` for icons.
  [seen]
- **Format** [seen]:

```
"In Game Actions"
{
    "actions"
    {
        "Controls"                          action set (one or more; switched with ActivateActionSet)
        {
            "title"   "#Set_Title"
            "Button"                        digital actions: name -> localization token
            {
                "Confirm"   "#Action_Confirm"
                "Cancel"    "#Action_Cancel"
                …
            }
            "StickPadGyro"                  analog actions
            {
                "Joystick" { "title" "#Action_Joystick"  "input_mode" "joystick_move" }
            }
        }
    }
    "localization" { "english" { "Set_Title" "All Controls"  "Action_Confirm" "Proceed / End Turn" … } … }
}
```

- **Analog actions:** `input_mode` picks how the analog action reads. `joystick_move` is the
  stick-like one; a mouse-like mode (`absolute_mouse`) delivers mouse-style deltas, which is
  the native way to take gyro aim with no mouse emulation [unverified for a game we've
  modded].
- **Bindings in a layout:** `"binding" "game_action <set> <action>, …"` [exists].
- **For mods: yes, a mod can do this** [verified, PRAGMATA under Proton, Dec 2026]. Steam
  listed our layout as an official Steam Input API configuration (`game://<file>.vdf`,
  `bOfficial`, `bUsesSIAPI`). It needs code inside the game (`SteamInput()->Init()` +
  `SetInputActionManifestFilePath`; the absolute Windows path works under Proton) **and** a
  complete manifest: `major_revision`/`minor_revision`, a `configurations` block with a
  default layout per controller type, and `"legacy_set" "0"` on action sets. The minimal
  manifest above (Slay the Spire 2's shape) is refused when passed through the API. A
  manifest file with no code calling the API does nothing. Worked example:
  `src/apps/siapi-spike/`.
- **Binding analog actions in a layout:** a group gets `"gameactions" { "<Set>" "<Action>" }`,
  e.g. Deadlock binds its gyro group (mode `gyro_to_camera_angles`) to
  `GameControls GyroCamera`. Analog `input_mode`s seen: `joystick_move`, `absolute_mouse`,
  `joystick_to_camera_angles`, `flickstick_to_camera_angles`, `gyro_to_camera_angles`. [seen]
- **Mode shift**, seen in Deadlock: `"182" "button_diamond inactive modeshift"` in a preset's
  `group_source_bindings`. [seen]

## Recipes

**Gamepad + gyro mouse (always on)** [verified, PRAGMATA]: start from
`controller_neptune_gamepad_joystick`, add a `gyro_to_mouse` group, and set it active:
`"15" "gyro active"`.

**Trackpad as a touch D-pad sending face buttons** [verified, PRAGMATA hacking]: replace the
right trackpad's group with a `dpad` whose four directions bind `xinput_button Y/A/B/X`, and
set `requires_click "0"` in the group settings:

```
"group" { "id" "2" "mode" "dpad"
  "inputs" { "dpad_north" { "activators" { "Full_Press" { "bindings" { "binding" "xinput_button Y, , " } } } }
             "dpad_south" { … A … }  "dpad_east" { … B … }  "dpad_west" { … X … } }
  "settings" { "requires_click" "0" } }
```

**Hold a button for a layer** [seen, community layout]: on the button's `Full_Press`, bind the
normal key *and* `controller_action hold_layer <layer preset id> 0 0`. The layer's preset then
remaps sources only while the button is held.

## Gotchas (learned the hard way)

- **Line endings:** Steam writes these files with tab indentation and Unix line endings.
  Keep that style when editing.
- **Personal fields:** a layout carries `creator` (SteamID64) and `url` (local path). Strip
  both before sharing.
- **Controller index:** it's per connection; a single Steam Controller on a Steam Machine was
  index `1`. A sleeping controller has no layout.
- **Overlays:** an open overlay that captures the mouse (e.g. REFramework's menu) silently
  eats gyro → mouse.
