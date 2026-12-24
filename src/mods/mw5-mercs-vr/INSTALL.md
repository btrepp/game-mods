# mw5-mercs-vr by hand

VR for MechWarrior 5: Mercenaries on Linux or SteamOS, with a WiVRn headset. If you installed an older version
with its `install.sh`, run that with `--uninstall` first.

[modset](https://btrepp.github.io/game-mods/) installs the other mods here, like
[mw5-mercs-steam-input](https://github.com/btrepp/game-mods/tree/main/src/mods/mw5-mercs-steam-input), with
two commands. It can't do this one yet, so these are the steps by hand.

Start the game once if you haven't yet, then quit it.

- **The game folder:** right-click the game in Steam, then Manage > Browse local files.
- **The exe folder:** `MW5Mercs/Binaries/Win64` in the game folder.
- **AppData:** `compatdata/784080/pfx/drive_c/users/steamuser/AppData`, in the `steamapps` folder that has
  the game.

Files without a download are in the zip that this file came in.

## 1. Download

| File | SHA-256 |
|---|---|
| [MechWarriorVR 2.60](https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009), the main file. Nexus needs an account | `c033f2dadf96c96c6b451a0a90a69620f7e78eca30201adc3f01a8793c3e980f` |
| [UEVR nightly 01143](https://github.com/praydog/UEVR-nightly/releases/download/nightly-01143-4ee5c6b6162dee2291fc75f9dfc57667f6d45a2d/uevr.zip) | `4cd6932d1d01168178aef70499d40b101ea6f19868cf76099d8e0087ef8dc6d8` |
| [UE4SS 4.0.0](https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip) | `251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45` |
| [repak 0.2.3](https://github.com/trumank/repak/releases/download/v0.2.3/repak_cli-x86_64-unknown-linux-gnu.tar.xz), to patch the paks | `933bdb8e26f34e8fd70ea50201efca39df041de58aa83b1cd6eb83da124a2046` |

Unpack each into a folder of its own.

## 2. MechWarriorVR

Its paks need two small changes for game 1.16. `patch-paks.sh` makes changed copies in a new folder, and
installs nothing. In a terminal in this mod's folder:

```sh
bash patch-paks.sh path/to/repak path/to/MechWarriorVR/Paks patched
```

Then make the folder `MW5Mercs/Mods/MechWarriorVR` in the game folder, and put in it:

- `mod.json` and `Resources`, from MechWarriorVR
- `patched`, renamed to `Paks`

Turn the mod on in `MW5Mercs/Mods/modlist.json`. Add it to `modStatus` if there are other mods in there
already:

```json
{
	"modStatus": {
		"MechWarriorVR": { "bEnabled": true }
	}
}
```

## 3. UEVR

- Copy `version.dll` to the exe folder.
- Make a folder `uevr` in the exe folder. Copy `UEVRBackend.dll`, `UEVRPluginNullifier.dll`,
  `openvr_api.dll` and `LuaVR.dll` from UEVR to it.
- In `Engine/Binaries/ThirdParty` in the game folder, rename `Oculus` to `Oculus.off-for-uevr` and
  `OpenVR` to `OpenVR.off-for-uevr`. Do it again after Steam verifies the game's files.
- Copy what's in `profile` to `Roaming/UnrealVRMod/MechWarrior-Win64-Shipping` in AppData. If that
  folder is there already, move the old one away first.

## 4. Settings

In `Local/MW5Mercs/Saved/Config/WindowsNoEditor/Game.ini` in AppData, so that your head only looks and
doesn't aim:

```ini
[MechWarriorVR]
enableHeadAim=False
```

## 5. Readable HUD

Skip the first two steps if you have UE4SS from another mod.

- Copy `dwmapi.dll` and `ue4ss` from UE4SS to the exe folder. From `ue4ss`, you only need `UE4SS.dll`,
  `UE4SS-settings.ini` and `LICENSE`.
- In `ue4ss/UE4SS-settings.ini`, under `[Hooks]`, set these to `0`: `HookInitGameState`, `HookLoadMap`,
  `HookCallFunctionByNameWithArguments`, `HookBeginPlay`, `HookEndPlay`, `HookLocalPlayerExec`,
  `HookAActorTick`, `HookGameViewportClientTick`, `HookProcessConsoleExec`, `HookUStructLink`.
- Copy this mod's `ue4ss/HudContrast` to `ue4ss/Mods/HudContrast` in the exe folder.
- Add the line `HudContrast : 1` to `ue4ss/Mods/mods.txt`. Make the file if it isn't there.

## 6. Starting it

`launch.sh` starts the game in VR when a headset is connected, and flat otherwise. In a terminal in this
mod's folder:

```sh
mkdir -p ~/.local/share/mw5-mercs-vr ~/.local/share/applications
cp launch.sh ~/.local/share/mw5-mercs-vr/
chmod +x ~/.local/share/mw5-mercs-vr/launch.sh
cp mw5-mercs-vr.desktop ~/.local/share/applications/   # for WiVRn's app list
```

Open the game's Properties in Steam, and set its launch options to:

```
WINEDLLOVERRIDES="dwmapi,version=n,b" ~/.local/share/mw5-mercs-vr/launch.sh %command% -nohmd
```

With [mw5-mercs-steam-input](https://github.com/btrepp/game-mods/tree/main/src/mods/mw5-mercs-steam-input) too,
make that `dwmapi,version,xinput1_3=n,b`.

## Taking it out

1. Clear the launch options.
2. In the exe folder, delete `version.dll`, `uevr`, `uevr_loader.log` and `ue4ss/Mods/HudContrast`, and take
   its line out of `mods.txt`. If nothing else uses UE4SS, delete `ue4ss` and `dwmapi.dll` as well.
3. Delete `MW5Mercs/Mods/MechWarriorVR`, and take it out of `modlist.json`.
4. Name the `Oculus` and `OpenVR` folders as they were.
5. In AppData, delete `Roaming/UnrealVRMod/MechWarrior-Win64-Shipping`, or put your old one back.
6. Delete `~/.local/share/mw5-mercs-vr` and `~/.local/share/applications/mw5-mercs-vr.desktop`.
