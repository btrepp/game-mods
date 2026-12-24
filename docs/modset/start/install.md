# Install

Download the newest one. It's a single program, with nothing else to install.

| For | Download |
|---|---|
| Linux, SteamOS included (x64) | [modset-linux-x64.tar.gz](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-linux-x64.tar.gz) |
| Windows (x64) | [modset-windows-x64.zip](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-windows-x64.zip) |
| macOS, Apple and Intel | [modset-macos.tar.gz](https://github.com/btrepp/game-mods/releases?q=modset-&expanded=true#modset-macos.tar.gz) |

Then open a terminal in the folder you downloaded it to.

## Linux

```sh
tar -xzf modset-linux-x64.tar.gz
mkdir -p ~/.local/bin
mv modset ~/.local/bin/
~/.local/bin/modset help
```

On most systems `~/.local/bin` is on your `PATH`, so from a new terminal it's just `modset`. If it
isn't found, use the full path.

With nix, you can run it without downloading anything:

```sh
nix run github:btrepp/game-mods#modset -- help
```

## Windows

In PowerShell:

```powershell
Expand-Archive modset-windows-x64.zip -DestinationPath $HOME\modset
& $HOME\modset\modset.exe help
```

To type only `modset`, add that folder to your `PATH`. This does it for the open window:

```powershell
$env:Path += ";$HOME\modset"
```

## macOS

macOS stops programs it doesn't know from a browser. The `xattr` line allows this one. If it says
`No such xattr`, there was nothing to allow.

```sh
tar -xzf modset-macos.tar.gz
xattr -d com.apple.quarantine modset
sudo mkdir -p /usr/local/bin
sudo mv modset /usr/local/bin/
modset help
```
