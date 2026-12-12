# game-input-fixes

Fixes that let games work properly with a controller **plus gyro aiming** through
Steam Input (gyro → mouse), mostly tested with the 2026 Steam Controller on SteamOS / Linux.

The common problem: games switch between "controller" and "keyboard/mouse" modes. Gyro
arrives as mouse movement, so the game keeps flipping. Button prompts flicker, inputs get
dropped, or the mouse (and therefore gyro) is ignored. Each fix finds the game's mode switch
and makes it behave.

| Game | Fix | Status |
|---|---|---|
| [MechWarrior 5: Clans](src/mods/mw5-clans/) | one ini setting (`MW.ShowAsConsole=1`) | works |
| [PRAGMATA](src/mods/pragmata/) | small REFramework Lua script + Steam Input layout | works |

Each mod's `mod.json` declares the Steam app and the game builds it was tested on. Its
`install.sh` checks the installed build: code mods refuse untested builds unless you pass
`--force`, and config mods only warn.

`steam-input/` keeps our controller layouts under version control. They're not part of any
mod or release; the mods only need the Gamepad template with Gyro → Mouse.

## src/tools/

- `re-engine/`: REFramework plugin that dumps every method/field (with addresses), plus a
  disassembler that labels calls with those names. Used to find PRAGMATA's input code.
- `ue4ss/`: install UE4SS and dump an Unreal Engine game's classes. Used for MW5: Clans.

## Install

Each mod's folder is self-contained: download it (or its zip from the releases page) and
run its `install.sh`. With nix:

```
nix build github:btrepp/game-input-fixes#pragmata && ./result/install.sh
```

`nix build .#dist` builds the release zips; `nix build .#tdb-dump` builds the RE Engine dump plugin.

## License

MIT. Dependencies (REFramework, UE4SS) are downloaded at install time under their own licenses.
