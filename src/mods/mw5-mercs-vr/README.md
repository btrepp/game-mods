# mw5-mercs-vr

VR for **MechWarrior 5: Mercenaries** (Steam, Linux / SteamOS via Proton) with a headset
streamed by [WiVRn](https://github.com/WiVRn/WiVRn) (e.g. a Quest 3), played with a
gamepad. It sets up, pinned and patched for game 1.16:

- [MechWarriorVR](https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009) 2.60
  (cockpits, VR HUD), with its paks patched so new games and Instant Action start on 1.16;
- [UEVR](https://github.com/praydog/UEVR) (a pinned nightly), loaded by our
  [uevr-loader](../../apps/uevr-loader) once the main menu is up: no injector, no timers;
- a readable HUD: black outlines on the HUD text, crosshairs and icons, so it still reads
  on snow and fog (a UE4SS script, `HudContrast`);
- head look only: aim stays on the stick / gyro (MechWarriorVR's head aim off);
- a launch wrapper: VR when a WiVRn headset is connected, the normal flat game otherwise;
- an entry in WiVRn's headset app list.

Pairs with [mw5-mercs-steam-input](../mw5-mercs-steam-input), whose layout switches to
a VR layer (no touch menus, which you can't see in a headset) while UEVR runs. Neither
needs the other.

## Install

1. From the [MechWarriorVR Nexus page](https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009),
   download the main file **MechWarriorVR 2.60** into `~/Downloads`. That's the only
   download: its author doesn't allow re-uploading it, and Nexus needs an account, so
   install.sh finds it there by checksum (or pass `--mwvr ZIP`). Their separate "UEVR
   Plugins" file isn't needed: the plugins are built here from their MIT source.
2. Game closed, then from a release zip (or `nix build .#mw5-mercs-vr`):

   ```
   ./install.sh              # everything above
   ./install.sh --uninstall  # remove it all again
   ```

   It refuses game builds it wasn't tested on (modset.toml); `--force` tries anyway.
3. Set the game's Steam launch options to

   ```
   ~/.local/share/mw5-mercs-vr/launch.sh %command% -nohmd
   ```

4. Start WiVRn, connect the headset, and start the game from WiVRn's app list (or Steam).

## Controls in VR

| Key | |
|---|---|
| F9 | Recenter the view |
| F10 | UEVR: VR on / off |
| F8 | MechWarriorVR's Ares menu (settings) |

With mw5-mercs-steam-input these are on the controller; see its README ("In VR").

## Notes

- UEVR runs through OpenVR: WiVRn's xrizer, which Proton finds while a headset is
  connected. The UEVR profile is MechWarriorVR's settings with motion controllers off
  (`profile/`), plus their plugins built from source
  ([sicsix/MW5-UEVR-Plugins](https://github.com/sicsix/MW5-UEVR-Plugins), MIT, pinned;
  `plugins/clang.patch` makes it build with clang instead of MSVC).
- The engine's own VR plugins (Engine/Binaries/ThirdParty/Oculus, OpenVR) are moved aside
  (`*.off-for-uevr`); a Steam file verify puts them back, then rerun install.sh.
- `HudContrast` draws the HUD with the base game's cockpit-HUD material instead of
  MechWarriorVR's glow: not see-through-glowing anymore, but readable everywhere.
- How the game, MechWarriorVR and UEVR behave where this hooks in: [FINDINGS.md](FINDINGS.md).
