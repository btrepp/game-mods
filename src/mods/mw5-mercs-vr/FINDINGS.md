# MW5 Mercenaries in VR: what breaks and why

Game build 27075519 (1.16.405, UE 4.26), MechWarriorVR 2.60 (built for 1.14.390), UEVR
nightly 01143, Proton, WiVRn + Quest 3. Tags: [verified] tested here, [seen] observed
once or indirectly, [unverified] believed.

## New games and Instant Action don't start (MechWarriorVR on 1.16)

- `MechWarriorVR.pak` and `BATTLETECH_3015_Interfaces.pak` each ship a root
  `MW5Mercs/AssetRegistry.bin`. A mod pak's root registry replaces the game's, so the base
  `MWStartConditionsAsset`s (InstantAction, the campaign starts) can't be found; only DLC
  ones survive, from the DLC plugins' own registries. [verified]
- `UMWSaveGameSystem::NewGame` (0x1410a1850 in this build) looks up the FPrimaryAssetId
  `MWStartConditionsAsset:InstantAction`; on null it returns without a message, so
  "Launch" does nothing. [verified, gdb]
- Fix: repack both paks without that file (same pak version V11, mount
  `../../../MW5Mercs/`, path-hash seed). [verified]
- Then Instant Action crashes in `SpawnMechInSlot` ("Unknown code token 30"):
  MechWarriorVR_Overrides.pak's `InstantActionSceneManager` override is 1.14 bytecode.
  Dropped from the pak; missions run with the VR HUD. [verified]
- Removing any one MechWarriorVR pak disables the whole mod (bisecting by pak means
  nothing). [verified]
- repak's output isn't byte-reproducible (entry order varies run to run), so
  patch-paks.sh checks the repacked file list instead of a hash. [verified]

## UEVR under Proton

- Injecting at startup froze the game; uevr-loader loads UEVR once the render thread
  restarts at the main menu. [verified]
- UEVR hooks XInputGetState/SetState with safetyhook. Under Proton the hook's stub page
  was sometimes left rw- and the game thread faulted in a loop (2 of ~8 launches);
  uevr-loader hides xinput1_3/1_4 from UEVR. 10/10 clean launches after. [verified]
- The engine's Oculus/OpenVR plugins make UEVR ask for `-nohmd`; moved aside plus
  `-nohmd`, it attaches without that prompt. [verified]
- OpenVR (xrizer) is the runtime used; Proton finds it while WiVRn's headset is connected,
  which is also how launch.sh tells VR from flat (`~/.config/openxr/1/active_runtime.json`
  exists only then). [verified]

## The HUD is unreadable on bright maps

- MechWarriorVR's HUD is UMG widgets on WidgetComponents (`VR_*Crosshair_C`), ~506 m ahead,
  with `VR_Widget3DPassThrough_HUD_MTL`: additive, no depth test. Additive light can't
  darken, so on snow the text washes out and TextBlock outlines don't show. [verified]
- The engine's `Widget3DPassThrough_Translucent` shows outlines but does depth test: any
  terrain nearer than 506 m hides the HUD (pulled in to 10-20 m, ground and rocks still
  did). [verified]
- The base game's own `/Game/UI/Mech/Textures/MechHUD_MTL` is translucent *and* has no depth
  test, with the same widget parameters (SlateUI, TintColorAndOpacity, BackColor,
  OpacityFromTexture): a drop-in. Found by grepping material .uasset name tables in the
  base pak for `bDisableDepthTest` + `BLEND_Translucent`. [verified]
- Images can't be outlined: HudContrast wraps each in an Overlay with black copies offset
  ±2 px. The weapon-group "ready" squares are left alone: their Image stretches to its
  slot, and re-parenting turned the three squares into one bar. [verified]
