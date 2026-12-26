# A mod with several builds

`[platform.any]` is for every build of the game. Sections for one build add to it:

```toml
description = "Smoother frame pacing."
game = "git+https://github.com/someone/their-game"

[platform.any]
files."pacing.cfg" = "pacing.cfg"

[platform.linux-x64]
launch.command = "./pacing.sh %command%"
files."linux/pacing.sh" = "pacing.sh"
files."linux/libpacing.so" = "libpacing.so"

[platform.windows-x64]
files."windows/winmm.dll" = "winmm.dll"
```

It goes by the game's build, not the computer. A Windows game on Proton gets `windows-x64`.

- If both install the same file or have a `launch.command`, the build's own wins.
- With `any`, the mod installs on every build. If it only works on some, leave `any` out and list those. On
  the others, modset stops.

Each section can have its own `source`, like [bepinex-il2cpp](https://github.com/btrepp/game-mods/blob/main/dist/mods/bepinex-il2cpp/modset.toml)
does.
