# mw5-mercs-vr

VR for **MechWarrior 5: Mercenaries** (Steam, Linux / SteamOS via Proton) with a headset
streamed by [WiVRn](https://github.com/WiVRn/WiVRn) (e.g. a Quest 3), played with a
gamepad. It has:

- [MechWarriorVR](https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009) 2.60 (cockpits, VR HUD),
  [changed](../pak-drop/) so that new games and Instant Action start on game 1.16
- [UEVR](https://github.com/praydog/UEVR), started by [uevr-loader](../uevr-loader/) at the main menu
- a readable HUD: black outlines on the text, crosshairs and icons, also on snow and fog
- head look only: you still aim with the stick or gyro

Pairs with [mw5-mercs-steam-input](../mw5-mercs-steam-input), whose layout switches to
a VR layer (no touch menus, which you can't see in a headset) while UEVR runs. Neither
needs the other.

## Install

With [modset](https://btrepp.github.io/game-mods/), run:

```
modset add mw5-mercs git+https://github.com/btrepp/game-mods#dist/mods/mw5-mercs-vr
modset apply mw5-mercs
```

MechWarriorVR is only on Nexus, so `apply` offers to open its page. Download it there, and `apply` goes on by itself.

If you installed this before with `install.sh`, run that with `--uninstall` first. If you did it by hand, undo
that first.

Then start WiVRn, connect the headset, and only then start the game from Steam. Without a headset it may hang.

To play without VR, run `modset unapply mw5-mercs`. To go back to VR, apply it again. If you have
[another set](https://btrepp.github.io/game-mods/sets/several.html) for the game, modset asks which
one to use when you start it.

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
- The engine's own VR (`Oculus` and `OpenVR` in `Engine/Binaries/ThirdParty`) is kept out of the way. If modset
  [copied the mods](https://btrepp.github.io/game-mods/sets/where-files-go.html#copying-instead) into the game's
  folder, apply again after Steam verifies the game's files.
- `HudContrast` draws the HUD with the base game's cockpit-HUD material instead of
  MechWarriorVR's glow: not see-through-glowing anymore, but readable everywhere.
- How the game, MechWarriorVR and UEVR behave where this hooks in: [FINDINGS.md](../../../src/mods/mw5-mercs-vr/FINDINGS.md).
