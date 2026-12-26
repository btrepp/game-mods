# MechWarrior 5: Clans: how input reaches the game (build 21801410)

## XInput

The game loads `XINPUT1_4.dll` by name at runtime and reads pad 0 with `XInputGetState`.
Unreal only re-polls an empty pad slot after a Windows device-change message, which never
comes for pads Steam hides (SteamOS game mode), so the bridge keeps pad 0 "connected" while
Steam Input is active. [verified, virtual pad: menus, throttle, torso, legs, full stop]

## The game's own Steam Input reader (name collisions)

The exe has Unreal's SteamController plugin. Once Steam Input is initialised in the
process (the bridge does it), the plugin asks Steam for a digital action named after each
of the game's input action names (`GetDigitalActionHandle`, ISteamInput006 vtable +0x80)
and every frame reads those (`GetDigitalActionData`, +0x88), sending a press of the
gamepad key mapped to that action. [verified: disassembly at 0x146f115a1 / 0x146f11e76]
So a Steam action named like a game action fires twice: once through the bridge's XInput,
once through the plugin. "ToggleView" toggled twice (no visible change) and menu presses
doubled. [seen on a Steam Machine and the PC] The plugin then looks up the action's key;
for an action with no gamepad key the lookup fails and it reads a null pointer: the crash
at 0x146f11f90 (EXCEPTION_ACCESS_VIOLATION reading 0x8). [verified in a minidump; which
action triggered it: unverified, likely the new grip actions CenterTorso /
TargetNextHostile] Fix: every Steam action is prefixed `SI_`, a prefix no game name has.

A plain virtual Xbox pad with the bridge removed and Steam Input off moved the main menu
one item per D-pad tap; through the bridge it moved two. [verified] Whether the prefix
also fixes the D-pad: unverified (no game action is named "Down").

## UI modes, for switching Steam action sets

The mod switches the Steam action set with the game's mode. A UE4SS Lua script
(`ue4ss/Mods/SteamInputState`) reads the mode from game state, not from button presses,
and writes it to `steam_input_state.txt`; the bridge activates the set that
`xinput_bridge.txt` names for it. [verified: training mission, Dec 2026]

| mode | how it shows in game state | action set |
|---|---|---|
| start, title, pause, ... | a Kel screen with `InputMode` UIOnly (1) is up | Menu |
| main menu / hangar | no Kel screen, view target is not a mech | Menu |
| mission cinematic | `KelCinematicSkipOverlay` / `CinematicOverlay_BlackBars_C` (GameOnly) | Menu |
| battle grid | `KelPlayerController_C:GetViewTarget()` is `BattlegridPawn_C` | Battlegrid |
| command wheel (D-pad ↑) | `RadialMenuWidget_C.bSelectionWheelVisible` (in `HUD_C`) | Radial |
| cockpit | view target `DerivedMech_C`, none of the above | Piloting |

- The game's UI is a stack of `KelScreenWidget`s managed by `KelScreensSubSystem`
  (a `LocalPlayerSubsystem`): `RootLayerWidget.Layers[]` (7 layers: 6 `KelScreensOverlay`,
  1 `KelScreensSwitcher`), each layer's panel holds the active screens. Each screen has
  `InputMode` (`EKelScreenInputMode`: 0 GameOnly, 1 UIOnly, 2 GameAndUI), `bIsModal` and a
  `LayerTag`. In the cockpit all layers are empty. [verified]
  Seen: start `W_KelStartScreen_C` (L6), title `W_KelTitleScreen_C` (L6), pause
  `KelPauseScreenWidget_C` (L4), all UIOnly + modal.
- The battle grid and the command wheel are not Kel screens: the grid is
  `BattlegridCommandWidget_C` added to the viewport plus a camera switch; the wheel is a
  widget inside `HUD_C` that stays Visible and flips `bSelectionWheelVisible`. [verified]
- The main menu is not a Kel screen (front-end widgets, `MWFrontEndWidget.ScreenInputType`).
- Unverified: mechlab, starmap, mission debrief, dialogs, edit weapon groups (D-pad ←
  does nothing in the training mission). If one of them is a UIOnly Kel screen it
  already maps to Menu.

### UE4SS on this build (v4.0.0)

- Stock settings crash the game ~16 s after start, even with no mods. Turning off these
  `[Hooks]` fixes it (modset.toml does): InitGameState, LoadMap,
  CallFunctionByNameWithArguments, BeginPlay, EndPlay, LocalPlayerExec, AActorTick,
  GameViewportClientTick, ProcessConsoleExec, UStructLink. [verified: no crash across several sessions]
- Read UObjects only from `LoopInGameThreadWithDelay`; reads from `LoopAsync` crash.
- `KelLayerWidget:GetTopActiveScreen()` crashes natively when no screen is up; walk
  `Layers[]` instead.
- Hot reload (`EnableHotReloadSystem`) crashes; it is off by default.
- The mouse cursor is no signal: under Proton, `GetCursorInfo`/`GetClipCursor` read
  "shown, free" throughout (cockpit, pause, battle grid).

## Keyboard-only controls (for later action sets)

When mouse input switches the game to keyboard mode, the cockpit prompts show
**F1 "Order all starmates"** and **F2–F5** for each lancemate: direct lance orders the
pad only reaches through the command wheel. [seen] A bridge that also sends keys could
put them in a Steam action set (needs console mode so the keys don't flip the prompts;
unverified).

## Steam's action limits

Steam allows 256 digital and 24 analog actions per game (`STEAM_INPUT_MAX_DIGITAL_ACTIONS`,
`STEAM_INPUT_MAX_ANALOG_ACTIONS` in the SDK); 59 digital + 16 analog all fire. [verified]
An action named in several sets has one handle and fires in each set it is bound in.
[verified] (An earlier "48 digital" limit here was the bridge's own 64-entry mapping
table silently dropping the rest: fixed.)

## Binding Steam actions to game controls

- Input is Unreal's legacy action/axis mappings (`Default__InputSettings`); the player
  input object is `EnhancedPlayerInput`, but there are no Enhanced Input action assets.
  [verified]
- About 150 named actions. Gamepad keys cover only some; keyboard-only ones include
  `DispatchLanceMate1-4`, `DispatchLance`, `CancelOrders`, `FireWeaponGroup3/4/6`,
  `SetThrottleTo10..90/Max`, `CenterTorso`, `TargetNextHostile`/`Prev`,
  `ToggleNightVision`, `ToggleMASC`, `ToggleFreeLook`, `CycleECMMode`, `IssueOrder6/7`.
  Look axes: `GamepadLookHorizontal/Vertical`, `MouseLookHorizontal/Vertical`,
  `JoystickLook*`. [verified]
- Torso aim: `MWTorsoTwistComponent.TorsoInput.TorsoTarget.{Yaw,Pitch}` is an absolute
  target in degrees that `TorsoTwistState.CurrentPosition` eases to. Native code
  recomputes it every tick from the look axes: writing it from Lua, `ServerSendInput`,
  `SetFirstPersonControlYaw` and `AddYawInput` all have no lasting effect. [verified]
  So aim reaches the game through a look axis (mouse = full precision) or a native hook.
- Direct calls that exist: `MWMechWeaponSystemComponent.StartFireByWeaponGroup(enum)` /
  `StopFireByWeaponGroup`, `MWPlayerController.PostSquadOrder(Order, SquadCommandOrderInfo)`.
  Untested (weapons are disabled in the training mission; orders need an order object).

- Of the ~100 action mappings, 15 have a gamepad key; 42 keyboard-only ones have a native
  handler on the controller's or pawn's input component (callable), among them fire
  groups 3/4/6, `CenterTorso`, `Target{Next,Prev}Hostile`, `ClearTarget`,
  `TargetNearestFriendlyToCrosshair`, `ToggleOverride`, `TogglePower`, `CycleECMMode`,
  `ToggleMASC`/`ActivateMASC`, `ToggleFreeLook`, `Temporary`/`PermanentToggleArmLock`,
  `SetThrottleTo10..90/Max`, `ToggleThrottleDecay`, `Increase`/`DecreaseZoom`,
  `ToggleObjectivePanel`, `ToggleHUD`, `MoveAtFormationSpeed` (release only). Not
  callable: lance orders, `SwitchMech`, `ToggleAirstrike`, `CancelOrders`, `Sprint`. [seen]

- Fire groups on a pad: the game's default layout has RT 1/3, LT 2/4, LB 5/6 and RB
  "Weapon Group Switch" (`WeaponSwap`), a hold: `MWMechInputHandler.bWeaponSwapActive`
  is true only while RB is held, and `WeaponGroup{1,2,5}Shifted` latch per button so a
  group keeps firing if RB is let go mid-burst. [verified] Its "Alternative 3" layout
  instead has RT 1, LT 2, RB 3, LB 4, Y 5 and no group 6. [seen, Options > Controls]
- Holding the switch on a back grip: squeezed mid-burst it doesn't change the firing group
  (RT held fires 1 throughout); grip then RT fires 3 and keeps firing 3 after the grip is
  let go; left grip + LT fires 4, + LB fires 6. [verified, `FiringWeaponGroupMask`]
- Free look (`ToggleFreeLook`, a hold): while held, gyro / mouse look moves only the view
  and the torso stops following; on release the torso swings to the view. [verified] So
  it is no grip control: held by accident it spoils aim.
- Steam layout settings (read back from what Steam's editor saves): a trackpad D-pad's
  `"layout"` is `0` 4-way, `1` 8-way with overlap (the default), then analog emulation,
  cross gate; `gyro_ratchet_button_mask` bits 4-7 are A/B/X/Y, 20 right pad touch, 47
  right stick touch (the default enable set); touch menus fire on click by default.
  [verified]
- In game, the left pad's touch menu draws over the game while the pad is touched, with
  labels, highlighting the button under the thumb; touching the right pad turns the gyro
  on. [verified, fake controller] Pad clicks themselves are not tested: the fake
  controller's clicks don't reach Steam's layouts (virtual-steam-controller README).
  [unverified]
- A grip held with the release build reaches the game as RB and sets
  `bWeaponSwapActive`. [verified] Whether the weapon panel shows the bank can't be seen
  in the tutorial: its "WEAPONS DISABLED" banner stays after `SuppressedWeaponMask` is
  cleared. [unverified]
- The tutorial disables weapons with `MWMechWeaponSystemComponent.SuppressedWeaponMask`
  (63 = all six groups); writing 0 unsuppresses them. [seen] Teleport for testing:
  `pawn:K2_SetActorLocation(loc, false, {}, true)` (mind the terrain: it drops you).

### Calling the game's own handlers (what the bridge does)

- The legacy bindings live in each `UInputComponent` (UE 5.5 layout): `AxisBindings` at
  +0xC0 (0x38-byte entries, axis `FName` index at +4, delegate at +0x10); `ActionBindings`
  at +0x100 (16-byte `TSharedPtr`s; the binding has `EInputEvent` at +2, 0 pressed / 1
  released, `FName` at +4, delegate at +0x10). The delegate's instance holds the target
  object's `FWeakObjectPtr` index at +0x18 and the member function at +0x20; the
  object's `InternalIndex` is at +0xC. [verified]
- The pawn's input component binds the cockpit actions and axes to the mech's
  `MWMechInputHandler` (fire groups, `CenterTorso`, throttle presets, targeting,
  `MouseLookHorizontal/Vertical`, ...); the player controller's binds `InGameMenu`,
  `ScanMode`, `ToggleBattleGridPanel` and others. [verified]
- Calling a handler as `fn(handler_object)` / `fn(handler_object, float)` from the game
  thread behaves like the input: `CenterTorso` centers the torso; `MouseLookHorizontal`
  turns it about 1° per unit. [verified] The exe isn't relocated, so the functions sit at
  the same addresses every run; objects move per mission (the UE4SS script re-exports).
- `ToggleNightVision` is bound on the pawn's component for release only (no pressed
  binding); calling that handler toggles night vision. [verified] `ToggleMASC` and
  `ActivateMASC` are both bound. [seen]
- Lance orders (`DispatchLance*`, `IssueOrder*`, `CancelOrders`) are bound in no live
  input component in the cockpit (the controller's, the pawn's and `KelScanInputComponent`,
  the only three): the game reads them some other way. [seen] Not reachable by the bridge
  yet; the command wheel gives the same orders.

## Why the default layout is this way

- Triggers, bumpers and face buttons keep the game's own pad layout.
- The right pad is under the aiming thumb, so its clicks keep gyro on. The left pad takes the thumb off the throttle, so it
  has what's needed less often.
- 10° of controller turn is about 11° of torso, through the game's mouse look. [verified, fake controller]
