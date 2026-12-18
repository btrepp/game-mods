# MechWarrior 5: Clans: how input reaches the game (build 21801410)

## XInput

The game loads `XINPUT1_4.dll` by name at runtime and reads pad 0 with `XInputGetState`.
Unreal only re-polls an empty pad slot after a Windows device-change message, which never
comes for pads Steam hides (SteamOS game mode), so the bridge keeps pad 0 "connected" while
Steam Input is active. [verified, virtual pad: menus, throttle, torso, legs, full stop]

## UI modes, for switching Steam action sets (Dec 2026, unfinished)

Goal: switch the Steam action set with the game's mode (piloting, menus, battle grid, ...).

- The game's UI is a stack of `KelScreenWidget`s managed by `KelScreensSubSystem`
  (a `LocalPlayerSubsystem`): `RootLayerWidget.Layers[]` (7 layers: 6 `KelScreensOverlay`,
  1 `KelScreensSwitcher`), each layer's panel holds the active screens. Each screen has
  `InputMode` (`EKelScreenInputMode`: 0 GameOnly, 1 UIOnly, 2 GameAndUI), `bIsModal` and a
  `LayerTag`. In the cockpit all layers are empty. [seen via UE4SS, before the crash]
- The main menu is not a Kel screen (front-end widgets, `MWFrontEndWidget.ScreenInputType`).
- **UE4SS v4.0.0 crashes the game (null read at 0x8, inside UE4SS) within a second of any
  Lua read of these objects** (`GetTopActiveScreen`, or walking the layers), polled from
  `LoopAsync` or `LoopInGameThreadWithDelay`; also with hot reload enabled and no mods.
  So game-state detection through UE4SS is not usable on this build as is.
- The mouse cursor is no signal: under Proton, `GetCursorInfo`/`GetClipCursor` read
  "shown, free" throughout (cockpit, pause, battle grid).

Next idea: let the Steam Input layout switch action sets itself (the Menu / Battle grid
buttons also change the action set, Back/Cancel change it back), and have the bridge follow
`GetCurrentActionSet` instead of forcing one set.
