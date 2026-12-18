# pragmata-steam-input (design, in progress)

Make PRAGMATA a **native Steam Input API** game: Steam's layout editor and overlay show its
actions ("Jump / Glide / Hack down") instead of A/B/X/Y, layouts bind actions, and later action
sets follow the game's context (gameplay, aiming/hacking, menus). The mechanism is proven: see
`src/apps/siapi-spike/`.

## How it works (v1: one action set)

1. **Register:** a REFramework C plugin calls `SteamInput()->Init(false)` and
   `SetInputActionManifestFilePath(<game>\controller_config\game_actions_3357650.vdf)`, then
   `RunFrame` + `ActivateActionSet("Gameplay")` every frame.
2. **Read:** each frame, digital actions (`GetDigitalActionData`) and analog actions (`Move`,
   `Camera`, `Aim`, `Fire`).
3. **Feed the game as a virtual pad.** Once a game uses the API, Steam stops emulating a pad
   for it, so every input must come from the mod. The plugin writes the actions into the
   engine's merged pad device (`via.hid.GamePad.get_MergedDevice()` →
   `via.hid.GamePadDevice`: `set_Button(mask)`, `set_AxisL/R`, `set_AnalogL/R`, and
   probably `set_HijackMode(true)` so the hardware poll doesn't overwrite it). Each action
   presses the game's **own default pad button** for its commands, so gameplay, hacking,
   menus, prompts and the game's key config keep working unchanged.
4. **Gyro (v1):** the default layout keeps gyro → **mouse**, which
   `pragmata-suppress-mouse-switch` already blends into the camera. Later: a native analog
   `Camera` action fed straight into the camera.

## Default pad mapping (read from the game's `KeyAssign` data, build 24543093)

| action | pad (bit) | player commands | system (menu) commands |
|---|---|---|---|
| Jump | A `RDown` 32 | Jump, Glide, PuzzleDown | Decide |
| Item | B `RRight` 128 | Item, PuzzleRight | Cancel |
| Reload | X `RLeft` 64 | Reload, Scan, PuzzleLeft | GirlTalk, RLeft |
| Interact | Y `RUp` 16 | Interact, PuzzleUp | EventSkip, ResetAll, RUP |
| Partner | LB `LTrigTop` 256 | PartnerInteract, FillamentRemove | PrevTab, ModelMove |
| Dodge | RB `RTrigTop` 1024 | Dodge | NextTab |
| Aim (analog) | LT `LTrigBottom` 512 | Weapon, FocusCamera, PuzzleMode | ZoomOut, LTrigger |
| Fire (analog) | RT `RTrigBottom` 2048 | Trigger, FinishBlow, DirectlyWeapon | ZoomIn, RTrigger |
| Sprint | L3 `LStickPush` 4096 | Sprint, LockOn | |
| AutoHack | R3 `RStickPush` 8192 | AutoHack, CameraReset (L3+R3 = SpecialMove) | |
| MainGadget | D↑ `LUp` 1 | MainGadget | Up |
| SubGadget1/2/3 | D→/D↓/D← `LRight` 8 / `LDown` 2 / `LLeft` 4 | SubGadget1/2/3 | Right/Down/Left |
| Pause | Menu `CRight` 32768 | | Pause, HudDisplayOff |
| View | View `CLeft` 16384 | PuzzleSnakeProgressReset | |
| Move / Camera | left / right stick | Move / WatchHorizontal+Vertical | Emu*, Scroll* |

## Steps

1. Done: the manifest (`controller_config/game_actions_3357650.vdf`).
2. **Injection test.** Findings so far (Lua, in game):
   - Writing the **merged** device (`via.hid.GamePad.get_MergedDevice()`, a
     `via.hid.MergedGamePadDevice`) with `set_HijackMode(true)` + `set_Button(32)` is stored
     (reads back as `131104` = A + the derived `Decide` bit) but **doesn't reach the game**:
     `PlayerCommandUpdater.isDown(Jump)` was 0 out of 781 tapped frames in gameplay.
   - The game reads its **active pad**: `DeviceSystem.get_activePadDevice()` → `app.hid.Device`
     → `get_NativeDevice()`. Untested so far, because with the controller asleep there is no
     active pad at all.
   - **Implication:** under native Steam Input, Steam stops presenting an emulated pad, so
     there may be no pad device. The mod probably has to **create its own** pad device. Leads:
     `app.hid.Device.get_Virtual`, `DeviceSystem.createDevice` / `entryDevice` /
     `linkDevice`. Next: test with a controller awake (inject into the active pad's native
     device), then test creating a virtual device.
   - Test notes: `PlayerCommandUpdater.update` running means gameplay. Command hashes: Jump
     `2595772414`, Decide `3786011693`.
   - **Virtual pad plan:** devices are prefab objects. `DeviceSystem.createDevice` instantiates
     one, `entryDevice` registers it per user, and `requestLinkDevice` (what happens when a
     pad connects) creates one and **links it to a native device**. The engine ships dummy
     native pads (`via.hid.DummyXB`, `DummyDualshock`, `DummyDualSenseDevice`,
     `DummyNpadDevice`). So: construct a `DummyXB`, `requestLinkDevice(user, dummy)`, and drive
     it each frame. Signature check is pending (`device_probe.lua`, ready, needs the game
     running).
   - **Virtual pad, tested in game (Dec 2026):** `sdk.create_instance("via.hid.DummyDualSenseDevice")`
     plus `DeviceSystem.linkDevice(userHash, dummy)` returns true. The player's device
     (`getDevice(582733)`) then has the dummy as its native device, and `set_activePadDevice`
     works. (`via.hid.DummyXB` doesn't exist as a type.)
   - **What the commands read:** `GamePadButtonElement.getValue` reads the game-side device's
     cached `<GamePadButtonDown>` (`app.hid.Device +0x178`), not the native device. Writing
     `GamePadButtonDown/Trigger/Release` right before `PlayerCommandUpdater.update` sticks
     (read back 89/100). The other fields: `StickLeft/Right` (vec2), `AnalogLeft/Right`.
   - **Open:** in unattended remote launches `getValue` never runs at all, so the game isn't
     evaluating pad commands (no player control there), and `isDown(Jump)=0` proves nothing.
     Needs a control run in real gameplay, with the player in control, to confirm the
     cached-field injection.
3. Done: default layout `controller_config/pragmata_gamepad.vdf` (Steam Controller / Deck /
   DualSense / Xbox): all 18 actions on their default buttons, sticks and triggers as analog
   actions (`gameactions`), gyro → mouse.
4. Prototype plugin `plugin/`, C for fast iteration (port to Rust once proven):
   - `pragmata_steam_input.c`: registers the manifest, reads every action into a `PadState`
     each frame, and hands it to the virtual pad.
   - `vpad.c`: on the first gameplay command update, creates a `DummyDualSenseDevice`, links
     it to the player (`linkDevice(0x8E44D, …)`), makes it the active pad, then writes
     `GamePadButtonDown/Trigger/Release`, `StickLeft/Right` and `AnalogLeft/Right` in a
     pre-hook on `PlayerCommandUpdater.update`, all through the REFramework C API.
   - **Go/no-go test mode:** create `pragmata_steam_input_test.txt` in the game folder. The
     plugin then skips Steam Input entirely, taps A every 120 command updates, and logs
     `isDown(Jump)` to `pragmata_steam_input.log`. Run it **while in control of the
     character**. If Jump counts go up and the character jumps, injection works.
   Build: `zig cc -target x86_64-windows-gnu -O2 -shared -o pragmata_steam_input.dll pragmata_steam_input.c vpad.c`.
5. Playtest, then action sets: `Aim` layer (gyro on, face buttons named as hack directions) and
   `Menu`.

## Update 2026-12-18: the XInput bridge replaces the plugin route

PRAGMATA loads `XINPUT1_4.dll` by name, so [`steam-input-bridge`](../../apps/steam-input-bridge/)
works for it directly: `controller_config/xinput_bridge.txt` maps each Steam action to the game's
default Xbox button, and the bridge feeds them to the game's own XInput path. Verified with a
virtual pad: Steam actions → bridge → XInput A/B/X/Y in the game, and A advanced the title
screen to the main menu (Xbox prompts). The memory-injection plugin and virtual DualSense above
are no longer needed for input and were removed (see git history). Install: bridge as `xinput1_4.dll` next to `PRAGMATA.exe`,
`controller_config/` beside it, `"xinput1_4"="native,builtin"` in the prefix's DllOverrides.
