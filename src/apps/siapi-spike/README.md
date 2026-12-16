# siapi-spike: native Steam Input for a game that doesn't ship it

Question: can a mod make a game into a **native Steam Input API** game, so that Steam shows the
game's own action names, action sets and official layouts (like Slay the Spire 2 or Deadlock)?

**Answer: yes** [verified Dec 2026, SteamOS + Proton, PRAGMATA build 24543093]. With this
REFramework plugin running inside PRAGMATA, Steam listed our layout as
`"game-mods test"  game://pragmata_gamepad.vdf  official: true  siapi: true`, exactly like
Slay the Spire 2's "Official Configuration".

## What it takes

1. **From inside the game** (`siapi_spike.c`): `SteamInput()->Init(false)`, then
   `SetInputActionManifestFilePath(<absolute Windows path>)`. Under Proton the Windows path
   (`S:\...\controller_config\game_actions_<appid>.vdf`) works. It returns **true** once the
   manifest is complete; after that `GetActionSetHandle("Gameplay")` is non-zero and
   `GetConnectedControllers` reports the controller. Call `RunFrame` + `ActivateActionSet`
   every frame.
2. **A complete manifest** (`game_actions_3357650.vdf`). The minimal "actions + localization"
   file, Slay the Spire 2's format, was **refused**. What made it work, copied from Deadlock's
   `steam_input_manifest.vdf`:
   - `major_revision` / `minor_revision`;
   - `configurations`: per controller type (`controller_triton`, `controller_neptune`,
     `controller_xboxone`…) a default layout `path`, relative to the manifest's folder;
   - `"legacy_set" "0"` on each action set.
3. **A default layout** (`pragmata_gamepad.vdf`): a normal `controller_mappings` file that
   repeats the `actions` block, binds buttons with `game_action <Set> <Action>`, and binds
   analog actions by giving a group `"gameactions" { "<Set>" "<Action>" }` (e.g. a
   `gyro_to_mouse` group for a mouse-like `Camera` action).

A manifest file alone (no code calling the API) does nothing: Steam only loads manifests
automatically for games configured that way by their developer.

## Not done yet

The spike registers actions but doesn't feed them into the game, so selecting the layout would
leave controls dead. A real mod reads `GetDigitalActionData` / `GetAnalogActionData` each frame
and drives the game's input (for PRAGMATA: `PlayerCommandUpdater` commands and the camera).

Build: `zig cc -target x86_64-windows-gnu -O2 -shared -o siapi_spike.dll siapi_spike.c`.
Deploy: the DLL into `<game>/reframework/plugins/`, the two VDFs into `<game>/controller_config/`.
