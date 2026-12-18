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

**Status:** first run done (MW5, Dec 2026, Proton): the DLL loads, `SteamInput()->Init`
succeeds, Steam accepts the manifest (`SetInputActionManifestFilePath` = 1), and the action set
plus all 18 actions resolve. Not yet run with a controller connected, so whether input reaches the
game is unknown. The log now records connected-controller count and button changes for that
test. Steam pre-compiles Vulkan shaders before the first launch, which holds the game for
several minutes. Example data:
`src/mods/mw5-clans-steam-input/controller_config/`.

Build: `zig cc -target x86_64-windows-gnu -O2 -shared -o xinput1_4.dll bridge.c`.
