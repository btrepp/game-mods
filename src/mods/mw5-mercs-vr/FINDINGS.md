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
- Fix: drop that file from both paks. [verified with repacked paks; `pak-drop` only makes a new index, not tried in the
  game yet]
- Then Instant Action crashes in `SpawnMechInSlot` ("Unknown code token 30"):
  MechWarriorVR_Overrides.pak's `InstantActionSceneManager` override is 1.14 bytecode.
  Dropped from the pak; missions run with the VR HUD. [verified]
- Removing any one MechWarriorVR pak disables the whole mod (bisecting by pak means
  nothing). [verified]

## UEVR under Proton

- Injecting at startup froze the game; uevr-loader loads UEVR once the render thread
  restarts at the main menu. [verified]
- UEVR hooks XInputGetState/SetState with safetyhook. Under Proton the hook's stub page
  was sometimes left rw- and the game thread faulted in a loop (2 of ~8 launches);
  uevr-loader hides xinput1_3/1_4 from UEVR. 10/10 clean launches after. [verified]
- The engine's Oculus/OpenVR plugins make UEVR ask for `-nohmd`; moved aside plus
  `-nohmd`, it attaches without that prompt. [verified]
- OpenVR (xrizer) is the runtime used; Proton finds it while WiVRn's headset is connected.
  `~/.config/openxr/1/active_runtime.json` exists only then. [verified]
- With WiVRn's two variables set and no headset, xrizer 0.6 (in WiVRn 26.11's Flatpak) aborts: its Init
  fails, then `GetGenericInterface` unwraps a `None` (its issue #480). Commit d01051e fixes that, but isn't in
  a release yet. [verified, outside Proton]
- Even with that fix, a flat start may not follow: xrizer's `BIsHmdPresent` always says yes, so uevr-loader
  could think there's a headset. [unverified]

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
- MechWarriorVR's HUD plugin is meant to take over HUD drawing in VR: skip the engine's
  draw of non-opaque HUD widgets (`FWidget3DSceneProxy::GetDynamicMeshElements`) while in a
  mech, and draw their render targets in a pass that replaces motion blur. [seen, source]
- On game 1.16 the upstream build doesn't: its patterns for `AddMotionBlurVelocityPass`,
  `AddPass<FMotionBlurFilterPS>` and `FRendererModule::BeginRenderingViewFamily` match
  nothing (the renderer was rebuilt), `Offsets::FindAll` gives up at the first, and the
  engine draws the HUD. Same with the Nexus DLLs. [verified, UEVR log]
- Found again in 1.16 (`plugins/game-1.16.patch`, tried after the 1.12 patterns):
  AddMotionBlurVelocityPass is the one function besides its static init that references
  FMotionBlurVelocityFlattenCS's shader type; AddPass<FMotionBlurFilterPS> is the AddPass
  instance called right after AddMotionBlurFilterPass takes FMotionBlurFilterPS's type;
  BeginRenderingViewFamily is the function with the inlined DrawSceneCommand, in the
  renderer module's vtable. The ctor call / vtable lea moved from +0x7D/+0x50 to
  +0x7B/+0x45. With it every HUD hook resolves and "Mech HUD references acquired" is
  logged: the plugin draws the HUD in VR again. [verified, UEVR log]
- So in VR the material swap no longer matters; HudContrast's outlines and black copies
  are in the widgets' render targets, which the plugin's pass draws. [seen, source]
- One of three patched missions froze (game thread hung) ~2 min in; two ran 5 min clean.
  The Nexus build also froze once (menu). Not traced. [seen]
- Cameras' patterns for its GTAO and shadow fixes missed on 1.16 too. Found again (same
  patch): AddGTAOSpatialFilter via FGTAOSpatialFilterCS's shader type (same code as 1.12
  but for stack sizes); FSSAOShaderParameters::operator= (still copies 0x130 bytes) and its
  call in AddGTAOHorizonSearchIntegratePass (`lea rcx,[r14+0x30]`: the parameters are still
  0x30 before it, as the HZB fix assumes); GetNumViewDependentWholeSceneShadows as the
  virtual that calls the function reading r.Shadow.UnbuiltNumWholeSceneDynamicShadowCascades
  with View+0x278. All hooks resolve; a 5 min mission runs clean. [verified, UEVR log]
- The game uses GTAO in this setup (r.AmbientOcclusion.Method 1, r.GTAO.SpatialFilter 1),
  so the fixes apply. Whether 1.16 still has the darkening bug the spatial-filter swap
  fixes couldn't be judged with the simulated headset (too low-res, mech moving); with the
  swap, filter on is not darker than filter off. [seen]

## MechWarriorVR's UEVR plugins build from source

- github.com/sicsix/MW5-UEVR-Plugins (MIT) is the source of the four plugin DLLs in the
  Nexus "UEVR Plugins" file. Upstream builds with MSVC; with zig/clang four things fail:
  function pointer to `void*` without a cast (3 headers), and uevr's `API.hpp` holding a
  `static inline unique_ptr<API>` inside `API` (incomplete type). `plugins/clang.patch`.
  Their minhook/spdlog/openxr dirs aren't vendored; only glm (submodule) and minhook are
  used. [verified]
- Built DLLs export the same `uevr_plugin_initialize`/`uevr_plugin_required_version`; UEVR
  loads all four in a VR session (simulated headset), they log the same as the Nexus
  build, 3 of 3 launches pass like the Nexus build's 3 of 3, and an Instant Action mission
  runs with the HUD. [verified]
- The first launch after (re)installing the paks ran without MechWarriorVR (base HUD_C);
  the next launch had it. Seen once. [seen]

## MechWarriorVR's overrides are 1.14 copies

- Its mod.json says gameVersion 1.14.390; the game is 1.16.405. MechWarriorVR_Overrides.pak
  replaces 104 base assets (plus 16 it adds). [verified]
- Name tables of each override vs the 1.16 asset it replaces (override package paths
  `/ModOverride/MechWarriorVR_Overrides/...` read as `/Game/...`): most differences are
  its VR changes - markers stop ticking/drawing on screen (drawn in 3D instead), menu
  background blur removed, bridge lighting blockers removed, water/crystal materials lose
  screen-space effects. [verified, names; intent seen]
- Likely lost 1.16 content: PickupDecal and DLC1 PerimeterDecal in 1.16 also spawn a 3D
  ring mesh (PickupRing001_STM, EnemyPickupRing_MTI tinting, Ring001_STM); the overrides
  replace them with a decal plus MechWarriorVR's minimap perimeter and have no ring.
  MechBay_DeploymentScreen's override has no MapBuildData (baked lighting). [seen]
- The InstantActionSceneManager override, the one that broke Instant Action, is dropped by
  the patch (see above). [verified]

## What the mod is made of

- The UEVR profile is MechWarriorVR's settings with motion controllers off (`profile/`), plus their plugins built from
  source ([sicsix/MW5-UEVR-Plugins](https://github.com/sicsix/MW5-UEVR-Plugins), MIT, pinned). `plugins/clang.patch` makes
  them build with clang.
- `HudContrast` draws the HUD with the base game's cockpit material instead of MechWarriorVR's glow.
- The engine's own VR (`Oculus` and `OpenVR` in `Engine/Binaries/ThirdParty`) is hidden. If mods are copied in, apply again
  after Steam verifies the game's files.
