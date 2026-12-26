# steam-input-bridge (prototype)

A replacement `xinput1_4.dll` that makes a game a **native Steam Input** game while the game
keeps reading an ordinary Xbox pad:

```
Steam Controller → Steam (action manifest: named actions, action sets, our layout)
                 → bridge reads the actions → XInput state for pad 0 → game
```

Works for games that load XInput by name (MW5: Clans loads `XINPUT1_4.dll` at runtime). Under
Proton it needs `"xinput1_4"="native,builtin"` in the prefix `user.reg`. Per game, in
`%LOCALAPPDATA%/steam-input-bridge/<appid>/`, or else in `controller_config/` in the game's folder:

- `game_actions_<appid>.vdf`: the action manifest. It must be complete: revisions,
  `configurations` with a default layout per controller type, and `legacy_set "0"`. See
  `../siapi-spike/`.
- the default layout(s) it names;
- `xinput_bridge.txt`: `set <ActionSet>` lines (the first is the default), `<Action> <target>`
  lines (`A B X Y LB RB LT RT L3 R3 BACK START DUP DDOWN DLEFT DRIGHT LS RS`, or a game
  target, below), optional `state <word> <ActionSet>` lines, and an optional
  `vr-layer <ActionSetLayer>` line: while UEVR (a VR mod for Unreal games) is loaded in the
  game, the bridge activates that layer on every pad (for controls that must work without
  seeing Steam's overlay, which isn't drawn in the headset). [unverified: on a real headset]

Steam opens the manifest and layouts itself, from the path that the bridge gives it. It doesn't see what modset layers
over a game's folder, so our mods use the first place.

**Game targets (Unreal):** a Steam action can skip the Xbox pad and call the game's own
input handler for one of its named input actions, so controls the pad never had
(keyboard-only actions, mouse look) get a Steam action that is rebound in Steam like any other:

- `<Action> game <GameAction>`: a button; press/release call the handlers bound to
  `<GameAction>`'s pressed/released events.
- `<Action> game-axes <AxisX> <AxisY> <scaleX> <scaleY>`: an analog action (e.g.
  `absolute_mouse`, fed by gyro); each frame its delta × scale goes to the two axis handlers.

The bridge finds the handlers in the game's `UInputComponent` binding arrays (`unreal.c`).
A game-side script exports where to look to `steam_input_bind.txt` next to the executable:
`comp <addr>` (input components), `obj <addr>` (objects whose handlers may be called) and
`name <FName index> <Name>`; it rewrites the file when the pawn changes and the bridge
re-resolves. Calls run on the game thread (the game's own `XInputGetState` call), and each
handler's object is re-checked before every call. Offsets are UE 5.5's.

**Switching sets by game state:** a game-side mod writes one word to
`steam_input_state.txt` next to the executable; about four times a second the bridge reads
it and activates the set its `state` line names (unknown word → the default set). Actions of
every set are read each frame: buttons are OR'd, sticks only come from actions Steam reports
active, so an inactive set never zeroes a stick. MW5 uses a UE4SS script for this
(`../../mods/mw5-clans-steam-input/`).

Other pads, and pad 0 when Steam Input isn't active, pass through to the real XInput.
Logs to `steam_input_bridge.log` next to the executable.

**Status:** works end to end (MW5, Dec 2026, Proton, desktop Steam). The DLL loads,
`SteamInput()->Init` succeeds, Steam accepts the manifest and resolves the action set and all 18
actions. A virtual Xbox pad ([`../virtual-xpad/`](../virtual-xpad/)) pressing A/B/X/Y came out
as XInput A/B/X/Y in the game's own `XInputGetState` calls, and MW5 showed its gamepad "(A) Skip"
prompt in response. **PRAGMATA** (RE Engine, SteamOS) works the same way: a virtual A press
took it from "Press any button" to the main menu. No REFramework plugin is needed for input.
Played through PRAGMATA on a real Steam Controller: buttons, sticks, triggers, gyro
(mouse, outside the bridge) and rumble. [verified]

- Rumble: `XInputSetState` on pad 0 is kept and sent with `TriggerVibration` from the
  polling thread (Steam's API isn't thread-safe). [verified, PRAGMATA]
- Every connected controller drives pad 0: Steam can keep listing a stale controller first
  after a reconnect. [verified, MW5 with the fake controller]

Testing notes:
- Games may ask `XInputGetCapabilities` before ever reading state (PRAGMATA does), so Steam
  Input is started from a thread at load and pad 0 reports connected once it is active. Exports
  keep the real DLL's ordinals (`xinput1_4.def`, incl. `XInputGetStateEx` @100).
- Steam only exposes a pad to the game's Steam Input if Steam Input is on for that pad type.
  With "Xbox configuration support" off, the game sees 0 controllers until the per-game
  override is Enabled (`SteamClient.Apps.SetThirdPartyControllerConfiguration(appid, 2)` in
  Steam's CEF context, or game properties → Controller).
- Steam pre-compiles Vulkan shaders and shows a launch dialog before the first launch; both
  stall while the display is asleep (`kscreen-doctor --dpms on` unsticks them).

Examples, which [steam-input-layout](../steam-input-layout/) makes these files from:
`src/mods/*-steam-input/steam-input.toml`.

Build: `zig cc -target x86_64-windows-gnu -O2 -shared -o xinput1_4.dll bridge.c xinput1_4.def`.
