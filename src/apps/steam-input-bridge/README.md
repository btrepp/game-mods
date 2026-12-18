# steam-input-bridge (prototype)

A replacement `xinput1_4.dll` that makes a game a **native Steam Input** game while the game
keeps reading an ordinary Xbox pad:

```
Steam Controller → Steam (action manifest: named actions, action sets, our layout)
                 → bridge reads the actions → XInput state for pad 0 → game
```

Works for games that load XInput by name (MW5: Clans loads `XINPUT1_4.dll` at runtime). Under
Proton it needs `"xinput1_4"="native,builtin"` in the prefix `user.reg`. Per game, in
`<install>/controller_config/`:

- `game_actions_<appid>.vdf`: the action manifest. It must be complete: revisions,
  `configurations` with a default layout per controller type, and `legacy_set "0"`. See
  `../siapi-spike/`.
- the default layout(s) it names;
- `xinput_bridge.txt`: `set <ActionSet>` plus `<Action> <target>` lines (`A B X Y LB RB LT RT
  L3 R3 BACK START DUP DDOWN DLEFT DRIGHT LS RS`).

Other pads, and pad 0 when Steam Input isn't active, pass through to the real XInput.
Logs to `steam_input_bridge.log` next to the executable.

**Status:** works end to end (MW5, Dec 2026, Proton, desktop Steam). The DLL loads,
`SteamInput()->Init` succeeds, Steam accepts the manifest and resolves the action set and all 18
actions. A virtual Xbox pad ([`../virtual-xpad/`](../virtual-xpad/)) pressing A/B/X/Y came out
as XInput A/B/X/Y in the game's own `XInputGetState` calls, and MW5 showed its gamepad "(A) Skip"
prompt in response. Not yet tried: sticks/triggers in gameplay, a real Steam Controller, gyro.

Testing notes:
- Steam only exposes a pad to the game's Steam Input if Steam Input is on for that pad type.
  With "Xbox configuration support" off, the game sees 0 controllers until the per-game
  override is Enabled (`SteamClient.Apps.SetThirdPartyControllerConfiguration(appid, 2)` in
  Steam's CEF context, or game properties → Controller).
- Steam pre-compiles Vulkan shaders and shows a launch dialog before the first launch; both
  stall while the display is asleep (`kscreen-doctor --dpms on` unsticks them).

Example data:
`src/mods/mw5-clans-steam-input/controller_config/`.

Build: `zig cc -target x86_64-windows-gnu -O2 -shared -o xinput1_4.dll bridge.c`.
