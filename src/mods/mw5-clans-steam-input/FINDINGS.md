# MechWarrior 5: Clans: how input reaches the game (build 21801410)

## XInput

The game loads `XINPUT1_4.dll` by name at runtime and reads pad 0 with `XInputGetState`.
Unreal only re-polls an empty pad slot after a Windows device-change message, which never
comes for pads Steam hides (SteamOS game mode), so the bridge keeps pad 0 "connected" while
Steam Input is active. [verified, virtual pad: menus, throttle, torso, legs, full stop]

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
  `[Hooks]` fixes it (install.sh does): InitGameState, LoadMap,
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
