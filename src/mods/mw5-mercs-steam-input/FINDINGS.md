# MW5 Mercenaries: how input works where the mod hooks in

Build 27075519, Unreal Engine 4.26.2.

- **XInput:** the exe imports `XINPUT1_3.dll` by ordinal (2 XInputGetState, 3
  XInputSetState). No ISteamInput use of its own. [verified: dumped imports; the bridge
  installed as xinput1_3.dll with a `native,builtin` override loads and drives the game]
- **Input names:** DefaultInput.ini (pak is unencrypted) has 111 actions, 41 with pad keys;
  95 names are shared with MW5 Clans. Pad: LT/RT/LB/RB = fire groups 1-4, A = stop /
  interact, B = close command panel, X = cycle zoom, Y = center legs, L3 = jump jets,
  R3 = target nearest at crosshair, D-pad = command panel, Back = battle grid, Start =
  menu. Mouse look: `MouseLookHorizontal` / `MouseLookVertical`. [verified: read the ini]
- **Binding tables:** UInputComponent's axis/action arrays sit at +0xD0 / +0x110 (UE 5.5:
  +0xC0 / +0x100); delegate instances are laid out as in 5.5. [verified]
- **Handlers:** 115 of the mech's bindings are native and bound to the mech's
  `MechInputHandler` (an `MWMechInputHandler` UObject; not an ActorComponent, so it must
  be exported by name). The player controller's few bindings (SwitchMech, InGameMenu,
  AirStrikeModeEnter) are Blueprint dynamic delegates and aren't called by the bridge;
  they have pad buttons anyway. [verified: SetThrottleTo50 called by the bridge moved
  the mech; all 76 mapped game targets resolve]
- **Controller mode:** the game switches its prompts between pad and keyboard by the
  last input. Gyro through the mouse-look handlers doesn't count as mouse input: the
  pad HUD stays. [verified: virtual Steam Controller, stick then gyro]
- **Modes:** piloting = the pawn has a MechInputHandler, is the view target, no cursor,
  and `GameplayStatics.IsGamePaused` is false. The pause menu pauses the game. The
  battle grid is a cockpit overlay (game not paused), so it stays Piloting.
  [verified: state file flips on pause/resume]
- **UE4SS v4.0.0** runs with the hook set turned off for Clans. [verified]
- Unverified: campaign hangar / mech lab / star map (tested in Instant Action only),
  touch menu and pad clicks on a real controller, DLC game modes.
