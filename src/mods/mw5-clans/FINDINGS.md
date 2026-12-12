# How MW5: Clans picks the input type

Game build: UE 5.5.4, `MechWarrior-Win64-Shipping.exe` (Steam, 2026-12-12).

- The game has its own input type, `EKeyInputType { Keyboard_Mouse, GamePad, Joystick }`,
  separate from CommonInput's `ECommonInputType`.
- Source of truth: native `UMWGameViewportClient` (no reflected members), byte at `+0x3C0`.
  Its viewport input handlers call `SetInputType` (`0x145e1b6f0` in this build).
  Gyro-to-mouse arrives as mouse axis input → `Keyboard_Mouse`; sticks → `GamePad` → thrash.
- `AMWPlayerController` copies it every tick (`Player(+0x3B8)->ViewportClient(+0x78)->+0x3C0`)
  into `AMWPlayerController.InputType (+0xAE1)` and calls `ServerSetInputType`.
  ~30 Blueprint widgets react via `IMWInputListenerInterface::HandleOnInputTypeChanged`.
- `SetInputType` begins with:
  ```
  if (CVar MW.ShowAsConsole != 0) NewType = GamePad;
  ```
  `MW.ShowAsConsole` (int, default 0, flags 0 → settable from ini):
  "Valid values: 0:Windows, 1:Xbone, 2:XSX, 3:PS4, 4:PS5. Only affects PC".

So the game already has a "behave like console" switch that forces gamepad input type.
Set via user `Engine.ini`:

```
[SystemSettings]
MW.ShowAsConsole=1
```

User config path (Proton):
`compatdata/2000890/pfx/drive_c/users/steamuser/AppData/Local/MW5Clans/Saved/Config/Windows/Engine.ini`

## Dead ends
- CommonInput `bSupportsMouseAndKeyboard` / thrashing protection: the game's own
  `EKeyInputType` doesn't follow CommonInput, so these wouldn't fix it.
- UE4SS v4.0.0 loads fine; the probe's off-game-thread `LoopAsync` poll of UObjects crashed
  the game (null read) a few seconds after the dump. Dumps are in `dumps/` (gitignored).
