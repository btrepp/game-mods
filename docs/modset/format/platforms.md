# Platforms

`any`, or one of these:

| | x64 | arm64 | x86 |
|---|---|---|---|
| Linux | `linux-x64` | `linux-arm64` | `linux-x86` |
| Windows | `windows-x64` | `windows-arm64` | `windows-x86` |
| macOS | `macos-x64` | `macos-arm64` | |

This is the build of the game, not the computer. A Windows game on Proton is `windows-x64`. `any` is for
every build, and a section for one build adds to it and wins over it.

It reads the build from the game's program, in `exe-dir` first, then from the top of the game folder down.
If a folder has several, macOS comes before Linux, and Linux before Windows. If it can't tell, only mods
that have nothing but `any` install, unless you [pick one](../overrides/another-build.md).
