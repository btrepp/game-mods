# Another build of the game

modset checks which build of the game you have. A Windows game on Proton gets Windows files. If it gets
that wrong, pick the [platform](../format/platforms.md) for each package:

```toml
[override]
"git+https://github.com/btrepp/game-mods#dist/mods/bepinex-il2cpp" = { platform = "windows-x64" }
```
