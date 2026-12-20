# How PRAGMATA picks controller vs keyboard/mouse

Build 24543093 (Steam, Dec 2026). Found with `tools/re-engine` (TDB dump + disassembly).

- `app.hid.DeviceSystem.HIDInputModeHash` (field `+0xb0`) holds one exclusive mode:
  `0x9f6a16d6` = gamepad, `0x8ed272f5` = mouse/keyboard.
- `DeviceSystem.update` recomputes it every frame from the latest input. Any pad input
  gives gamepad; mouse/keyboard input gives mouse/keyboard. So gyro-to-mouse plus sticks
  flip it constantly, and holding a trigger (ADS) keeps it on gamepad.
- About 25 functions compare the field inline (not through the getters): prompts
  (`GuiIconReplacer`), cursor (`GuiManager.updateCursorParams`), device selection, and the
  camera (`PlayerCameraController.updateInput` runs **either** the pad updater **or** the
  mouse updater, depending on the field).
- `DeviceSystem.GetDeviceList` feeds the command system (`PlayerCommandUpdater`). In gamepad
  mode it returns only the active pad, so mouse input never becomes commands. In
  mouse/keyboard mode it returns every device, the pad included.
- The engine also has a native Steam Input API backend (`via.hid.ISteamInputGamePadDevice`,
  `UseISteamInput`), not used here. Native gyro aim exists, but only for DualSense.

## The fix (`pragmata_suppress_mouse_switch.lua`)

1. Around `DeviceSystem.update`: restore the real mode before, then pin the field to gamepad
   after. Everything else sees gamepad mode: prompts, movement, jetpack, buttons.
2. `GetDeviceList` sees mouse/keyboard, so commands come from every device (pad + mouse);
   gyro needs this (with it off, gyro stopped working). The list must not change between
   frames: it shrank to the pad alone for single frames every few seconds, and each change
   cancelled held buttons (hold-to-confirm failed ~45 of 50 times while the bridge log
   showed A held steadily). Likely cause: script hooks on other threads set the field back
   to pad mid-call. Pinning the field while `GetDeviceList` runs stopped the flips [seen,
   no pad-only lists logged] but not the cancels: with mouse and keyboard in the list held
   buttons fail even with Steam's gyro off (mouse idle). So the list is widened only while
   the gameplay camera runs (`PlayerCameraController.updateInput` in the last 5 frames);
   menus get the game's own list. [verified: hold A to upgrade works, gyro works]
3. Camera functions get their own per-frame choice: right stick moving → pad path;
   otherwise, if the mouse (gyro) moved → mouse path; otherwise → pad path.
4. When the stick *and* the mouse moved, the main camera blends them the way games that support
   both do, by adding: `updateInput`'s result (a `via.vec3` rotation) goes into
   `updateCameraObjectRotation(this, &rot, dt)`. A pre-hook there calls it with
   `rot + CameraMouseInputUpdater.update(FollowTarget, CurrentRequest[+0x3d])` and skips
   the original. Gyro stays true gyro → mouse during a stick pan.

## REFramework lessons

- Post-hooks on `PlayerCameraController.updateInput` never fire in this build; do the work
  in a pre-hook of the next call instead.
- `updateInput` returns a struct, so the native call has a hidden return pointer first and
  `this` is `args[3]`, not `args[2]`. Find `this` by type, not position.
- The game's native gyro path (`CameraInputGyro`) is rate-based (threshold, delay,
  `OptionRateMin/Max`), joystick-like, so it's deliberately not used for gyro → mouse.
4. The GUI mouse pointer is never shown.
