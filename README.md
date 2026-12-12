# game-mods

Small mods for PC games, made and tested on Linux / SteamOS (Proton), usually on a Steam
Machine with the 2026 Steam Controller. Each mod is named for what it does, records which
game builds it was tested on, and explains in its FINDINGS.md how the game works where the
mod hooks in.

## Mods

| Mod | Game | What it does | Tested builds |
|---|---|---|---|
| [mw5-clans-console-mode](src/mods/mw5-clans-console-mode/) | MechWarrior 5: Clans | Turns on the game's console mode (`MW.ShowAsConsole`): controller prompts and controls that keep working with Steam Input gyro → mouse | 21801410 |
| [pragmata-suppress-mouse-switch](src/mods/pragmata-suppress-mouse-switch/) | PRAGMATA | Stops mouse input from switching the game out of controller mode; the camera still takes mouse movement, including in ADS (e.g. Steam Input gyro → mouse) | 24543093 |

Each mod folder is self-contained: download it (or its zip from the releases page) and run
`install.sh`. Code mods refuse untested game builds unless you pass `--force`; config mods
only warn. With nix:

```
nix build github:btrepp/game-mods#pragmata-suppress-mouse-switch && ./result/install.sh
```

## Also here

- `src/steam-input/<game>/`: our Steam Input layouts, kept under version control. They're
  not part of any mod or release, and no mod depends on them.
- `src/apps/re-engine/`: REFramework plugin that dumps every method and field (with
  addresses), plus a disassembler that labels calls with those names. Finds code in RE
  Engine games.
- `src/apps/ue4ss/`: installs UE4SS and dumps an Unreal Engine game's classes.
- `nix build .#dist` builds the release zips; `nix build .#tdb-dump` builds the RE Engine
  dump plugin.

## License

MIT. Dependencies (REFramework, UE4SS) are downloaded at install time under their own licenses.
