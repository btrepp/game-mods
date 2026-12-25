# game-mods

Mods for PC games, mostly for playing with a Steam Controller on Linux and SteamOS. Also the home of
**modset**, a mod manager that works like NixOS: you list the mods you want, and it makes the game match.

- **[Catalogue](https://btrepp.github.io/game-mods/catalogue/)**: find a mod and how to install it
- **[modset's docs](https://btrepp.github.io/game-mods/)**: install it, use it, and make your own packages

## Installing a mod

[Install modset](https://btrepp.github.io/game-mods/start/install.html), then for example:

```
modset add pragmata git+https://github.com/btrepp/game-mods#src/mods/pragmata-suppress-mouse-switch
modset apply pragmata
```

## Contributing

[HACKING.md](HACKING.md) is how to build and add things, [LAYOUT.md](LAYOUT.md) is where everything is, and
[PRINCIPLES.md](PRINCIPLES.md) is what we go by. Tools for making mods are in [src/apps](src/apps/).

## License

MIT. Mod loaders and other people's mods are downloaded from their own sites, under their own licenses.
Third-party code that's built here (MechWarriorVR's UEVR plugins, MIT) ships with its license.
