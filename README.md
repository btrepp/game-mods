# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), usually on a Steam
Machine with the 2026 Steam Controller. Each mod is named for what it does, records which
game builds it was tested on, and explains in its FINDINGS.md how the game works where the
mod hooks in.

## Mods

| Mod | Game | What it does |
|---|---|---|
| [mw5-clans-console-mode](src/mods/mw5-clans-console-mode/) | MechWarrior 5: Clans | Turns on the game's console mode (`MW.ShowAsConsole`): controller prompts and controls that keep working with Steam Input gyro → mouse |
| [mw5-clans-steam-input](src/mods/mw5-clans-steam-input/) | MechWarrior 5: Clans | Native Steam Input: the game's own actions and a default layout in Steam (via an XInput bridge) |
| [mw5-mercs-steam-input](src/mods/mw5-mercs-steam-input/) | MechWarrior 5: Mercenaries | Native Steam Input: the game's own actions, a default layout, and a VR layer used blind in a headset |
| [mw5-mercs-vr](src/mods/mw5-mercs-vr/) | MechWarrior 5: Mercenaries | VR with a WiVRn headset: MechWarriorVR patched for 1.16 (Instant Action works), UEVR, a HUD readable on snow and fog |
| [pragmata-suppress-mouse-switch](src/mods/pragmata-suppress-mouse-switch/) | PRAGMATA | Stops mouse input from switching the game out of controller mode; the camera still takes mouse movement, including in ADS (e.g. Steam Input gyro → mouse) |
| [pragmata-steam-input](src/mods/pragmata-steam-input/) | PRAGMATA | Native Steam Input: the game's own actions and a default layout in Steam (via an XInput bridge) |
| [stage-tour-random-song](src/mods/stage-tour-random-song/) | STAGE TOUR | One button in the song list jumps to a random song (native Linux build, BepInEx 6) |

[modset](src/apps/modset/) installs them all except mw5-mercs-vr. For example:

```
modset add pragmata github:btrepp/game-mods#pragmata-suppress-mouse-switch
modset apply pragmata
```

It's one program for Linux, Windows or macOS. [Its documentation](docs/modset/README.md) says how to
get it, and how to make packages for it. Each mod's README has the line to run, and the
[catalogue](https://btrepp.github.io/game-mods/catalogue.html) is about all of them.

If you'd rather not use modset, each mod's zip on the releases page has an `INSTALL.md` with the same
steps by hand. They're on [the site](https://btrepp.github.io/game-mods/catalogue.html) too.

## Also here

- `src/mods/` also has the mod loaders these mods require (BepInEx, REFramework, UE4SS), as
  packages that point at the official downloads, and a small package describing each game.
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
