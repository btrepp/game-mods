# Platforms

`any`, or one of these:

| | x64 | arm64 | x86 |
|---|---|---|---|
| Linux | `linux-x64` | `linux-arm64` | `linux-x86` |
| Windows | `windows-x64` | `windows-arm64` | `windows-x86` |
| macOS | `macos-x64` | `macos-arm64` | |

This is the build of the game, not the computer. A Windows game on Proton is `windows-x64`. modset uses `any`
if there's no section for the build, or if it can't tell.

It reads the build from the game's program, in `exe-dir` first, then from the top of the game folder down.
If a folder has several, macOS comes before Linux, and Linux before Windows.
