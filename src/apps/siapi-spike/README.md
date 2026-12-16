# siapi-spike (negative result, kept for reference)

Question: can a mod make a game that doesn't use the Steam Input API into one, so that Steam
shows the game's own action names and action sets? Answer, as of Dec 2026 (SteamOS, Proton,
PRAGMATA build 24543093): **no, not from inside the game.**

What was tried:
1. **A manifest file only:** `game_actions_<appid>.vdf` in the game's `controller_config/`
   (where Slay the Spire 2 ships its own). No effect on reload or with the game running;
   Steam kept reporting `bUsesSIAPI: false`.
2. **This REFramework plugin, `siapi_spike.c`:** inside the game it calls `SteamInput()->Init()`,
   which **succeeds**. But `SetInputActionManifestFilePath` returns **false**, whether given the
   Windows path or the Linux path (via `wine_get_unix_file_name`), and whether called before or
   after `Init`. With no manifest there's no action set, and `GetConnectedControllers` returns 0.

Conclusion: Steam only uses action manifests for apps Valve has configured as Steam Input API
games. Slay the Spire 2 never calls `SetInputActionManifestFilePath`; Steam loads its manifest
itself. A mod can't turn that on. What stays possible: layout labels (`"xinput_button A, Jump, "`)
for named bindings in the overlay, and in-game fixes like `src/mods/pragmata-suppress-mouse-switch`.

Build (for the record): `zig cc -target x86_64-windows-gnu -O2 -shared -o siapi_spike.dll siapi_spike.c`
with `../re-engine/API.h` next to it.
