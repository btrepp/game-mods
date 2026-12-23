# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), usually on a Steam
Machine with the 2026 Steam Controller. Each mod is named for what it does, records which
game builds it was tested on, and explains in its FINDINGS.md how the game works where the
mod hooks in.

## Mods

| Mod | Game | What it does | Tested builds |
|---|---|---|---|
| [mw5-clans-console-mode](src/mods/mw5-clans-console-mode/) | MechWarrior 5: Clans | Turns on the game's console mode (`MW.ShowAsConsole`): controller prompts and controls that keep working with Steam Input gyro → mouse | 21801410 |
| [mw5-clans-steam-input](src/mods/mw5-clans-steam-input/) | MechWarrior 5: Clans | Native Steam Input: the game's own actions and a default layout in Steam (via an XInput bridge) | 21801410 |
| [mw5-mercs-steam-input](src/mods/mw5-mercs-steam-input/) | MechWarrior 5: Mercenaries | Native Steam Input: the game's own actions, a default layout, and a VR layer used blind in a headset | 27075519 |
| [mw5-mercs-vr](src/mods/mw5-mercs-vr/) | MechWarrior 5: Mercenaries | VR with a WiVRn headset: MechWarriorVR patched for 1.16 (Instant Action works), UEVR, a HUD readable on snow and fog | 27075519 |
| [pragmata-suppress-mouse-switch](src/mods/pragmata-suppress-mouse-switch/) | PRAGMATA | Stops mouse input from switching the game out of controller mode; the camera still takes mouse movement, including in ADS (e.g. Steam Input gyro → mouse) | 24543093 |
| [pragmata-steam-input](src/mods/pragmata-steam-input/) | PRAGMATA | Native Steam Input: the game's own actions and a default layout in Steam (via an XInput bridge) | 24543093 |
| [stage-tour-random-song](src/mods/stage-tour-random-song/) | STAGE TOUR | One button in the song list jumps to a random song (native Linux build, BepInEx 6) | 27382270 |

[modset](src/apps/modset/) installs them all except mw5-mercs-vr. List the ones you want for a
game:

```toml
# ~/.config/modset/games/pragmata.toml
[mods]
"github:btrepp/game-mods#pragmata-suppress-mouse-switch" = true
```

```
nix run github:btrepp/game-mods#modset -- apply
```

Each mod's zip on the releases page also has an `install.sh` that works without modset. The ones
for code mods refuse untested game builds unless you pass `--force`; config mods only warn.

## Also here

- `src/mods/` also has the mod loaders these mods require (BepInEx, REFramework, UE4SS), as
  packages that point at the official downloads.
- `src/apps/re-engine/`: REFramework plugin that dumps every method and field (with
  addresses), plus a disassembler that labels calls with those names. Finds code in RE
  Engine games.
- `src/apps/uevr-loader/`: a version.dll proxy that loads UEVR into an Unreal game at the main
  menu, without an injector, and keeps it off XInput (a Proton freeze).
- `src/apps/ue4ss/`: installs UE4SS and dumps an Unreal Engine game's classes.
- `src/apps/steam-input/`: Rust CLI that reads, switches, and applies Steam Input layouts live
  (no Steam restart) through the Steam client's own JS API.
- [docs/steam-input-layouts.md](docs/steam-input-layouts.md): how Steam Input layout files
  work (modes, activators, bindings, presets, layers, gyro), written for authoring layouts by
  hand or with an LLM.
- `nix build .#dist` builds the release zips; `nix build .#tdb-dump` builds the RE Engine
  dump plugin. CI (`.github/workflows/release.yml`) builds the zips on every push, and on
  `main` releases each mod whose files changed, as `<mod>-<hash>` (a hash of the built package).

## License

MIT. Dependencies (REFramework, UE4SS, UEVR) are downloaded at install time under their own licenses;
third-party code built here (MechWarriorVR's UEVR plugins, MIT) ships with its license.
