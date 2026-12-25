# game-mods

Mods for PC games, mostly for playing with a Steam Controller on Linux and SteamOS. Also the home of
**modset**, a mod manager that works like NixOS: you list the mods you want, and it makes the game match.

- **[Catalogue](https://btrepp.github.io/game-mods/catalogue/)**: find a mod and how to install it
- **[modset's docs](https://btrepp.github.io/game-mods/)**: install it, use it, and make your own packages

## Installing a mod

[Install modset](https://btrepp.github.io/game-mods/start/install.html), then for example:

```
modset add pragmata github:btrepp/game-mods#pragmata-suppress-mouse-switch
modset apply pragmata
```

## Mods

| Game | Mod | What it does |
|---|---|---|
| MechWarrior 5: Clans | [mw5-clans-steam-input](src/mods/mw5-clans-steam-input/) | Native Steam Input, with gyro aim |
| | [mw5-clans-console-mode](src/mods/mw5-clans-console-mode/) | Gyro aim doesn't flip the game to keyboard and mouse |
| MechWarrior 5: Mercenaries | [mw5-mercs-steam-input](src/mods/mw5-mercs-steam-input/) | Native Steam Input, with gyro aim |
| | [mw5-mercs-vr](src/mods/mw5-mercs-vr/) | VR with a WiVRn headset, with a readable HUD |
| PRAGMATA | [pragmata-steam-input](src/mods/pragmata-steam-input/) | Native Steam Input, with gyro aim |
| | [pragmata-suppress-mouse-switch](src/mods/pragmata-suppress-mouse-switch/) | Mouse input doesn't switch the game out of controller mode |
| STAGE TOUR | [stage-tour-random-song](src/mods/stage-tour-random-song/) | One button jumps to a random song |
| Any, on Linux | [offline](src/mods/offline/) | Starts the game with no network, so a modded game can't end up online |

## Tools for making mods

- [ini](src/mods/ini/), [json](src/mods/json/), [bps](src/mods/bps/) and [pak-drop](src/mods/pak-drop/): change files
  as modset installs a mod. [Anyone can write one](docs/modset/packages/tool.md)
- [steam-input](src/apps/steam-input/): read, switch and apply Steam Input layouts without restarting Steam
- [steam-input-bridge](src/apps/steam-input-bridge/): gives a game native Steam Input
- [Steam Input layouts](docs/steam-input-layouts.md): a reference for writing them by hand or with an LLM
- [virtual-steam-controller](src/apps/virtual-steam-controller/) and [virtual-xpad](src/apps/virtual-xpad/):
  controllers for testing without one
- [re-engine](src/apps/re-engine/): list the methods and fields of an RE Engine game
- [ue4ss](src/apps/ue4ss/): list the classes of an Unreal game

## Contributing

[HACKING.md](HACKING.md) is how to build, test and add things. [LAYOUT.md](LAYOUT.md) is
where everything is, and [PRINCIPLES.md](PRINCIPLES.md) is what we go by.

## License

MIT. Mod loaders and other people's mods are downloaded from their own sites, under their own licenses.
Third-party code that's built here (MechWarriorVR's UEVR plugins, MIT) ships with its license.
