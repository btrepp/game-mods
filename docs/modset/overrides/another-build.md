# Another build of the game

modset looks at the game's program to see which build it is, so a Windows game on Proton gets
Windows files. If it can't tell or gets it wrong, say which [platform](../format/platforms.md) to use for
each package:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp" = { platform = "windows-x64" }
```
