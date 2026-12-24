# Platforms

`any`, or one of these:

| | x64 | arm64 | x86 |
|---|---|---|---|
| Linux | `linux-x64` | `linux-arm64` | `linux-x86` |
| Windows | `windows-x64` | `windows-arm64` | `windows-x86` |
| macOS | `macos-x64` | `macos-arm64` | |

It's the build of the game that counts, not the computer. `any` is used if there's no section for that
build, or if modset can't tell which it is.

modset finds out from the first bytes of the game's programs. It looks in `exe-dir` first, then from
the top of the game folder down. If a folder has several, a macOS build comes before Linux, and Linux
before Windows.
