# A mod with several builds

If the builds of the game need different files, give each a section:

```toml
description = "Smoother frame pacing."
game = "github:someone/their-game"

[platform.linux-x64]
launch.command = "./pacing.sh %command%"
files."linux/pacing.sh" = "pacing.sh"
files."linux/libpacing.so" = "libpacing.so"

[platform.windows-x64]
files."windows/winmm.dll" = "winmm.dll"
```

It goes by the game's build, not the computer. A Windows game on Proton gets `windows-x64`.

modset uses one section. `any` is for builds that don't have their own. Without a section that fits, it
stops.

Each section can have its own `source`, like [bepinex-il2cpp](https://github.com/btrepp/game-mods/blob/main/src/mods/bepinex-il2cpp/modset.toml)
does.
