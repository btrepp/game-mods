# mw5-mercs-vr

VR for MechWarrior 5: Mercenaries on Linux, with a headset on [WiVRn](https://github.com/WiVRn/WiVRn), like a Quest 3. You
play with a gamepad, and aim with the stick or gyro: your head only looks. It has:

- [MechWarriorVR](https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009), changed to work on game 1.16
- [UEVR](https://github.com/praydog/UEVR), which starts by itself at the main menu
- a HUD you can read on snow and in fog

## Install

With [modset](https://btrepp.github.io/game-mods/):

```
modset add mw5-mercs git+https://github.com/btrepp/game-mods#dist/mods/mw5-mercs-vr
modset apply mw5-mercs
```

MechWarriorVR is on Nexus, so `apply` offers to open its page. Download it there, and `apply` goes on by itself.

For gyro aim and VR controls on your controller, add [mw5-mercs-steam-input](../mw5-mercs-steam-input/) too.

## Play

Start WiVRn and connect the headset, then start the game from Steam. Without a headset it may hang.

| Key | Does |
|---|---|
| F9 | recenters the view |
| F10 | turns VR on or off |
| F8 | opens MechWarriorVR's settings |

To play flat, run `modset unapply mw5-mercs`, or make [another set](https://btrepp.github.io/game-mods/sets/several.html) and
pick one as the game starts.

[How it works](../../../src/mods/mw5-mercs-vr/FINDINGS.md)
