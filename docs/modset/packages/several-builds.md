# A mod with several builds

If a mod has compiled code, each build of the game needs its own files. Give each a section:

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

Only one section is used. If there's an `any` as well, it's for builds without a section of their own,
and nothing in it is added to theirs. If there's nothing for a player's build, modset says so instead
of installing.

Each section can have its own `source`, like [bepinex-il2cpp](https://github.com/btrepp/game-mods/blob/main/src/mods/bepinex-il2cpp/modset.toml)
does. The files all come from there then, not from your package.
