# How it hooks in

Unity 6000.3.19f1, IL2CPP metadata v39, native Linux, game build 27382270.

## BepInEx 6 build 793 crashes this build by default

SIGSEGV in `il2cpp_runtime_class_init`, right after "Chainloader initialized".

- `UnityLogListening = true` (the default) converts a managed delegate, which sets up
  Il2CppInterop's class injection and its hooks.
- The last hooked call before the crash is `MetadataCache::GetTypeInfoFromTypeDefinitionIndex`.
  Il2CppInterop's master describes the same fault on Linux (ELF) builds: its search stops at
  `GetTypeInfoFromHandle`, so the hook gets a handle where it expects an index. Build 793
  has Il2CppInterop 1.5.3, which appears not to have that fix (not confirmed in its source).
- Workaround: `UnityLogListening = false`, and a plugin that never injects a class or
  converts a delegate (no custom MonoBehaviour, no `UnityEvent.AddListener`).

## Hooks

- `MusicLibrary.OnEnable` / `OnDisable`: which song list is on screen.
- `PageManager.HandleMenuAction(int, in MenuInput)`: every menu button. A native detour that
  reads the struct in place. Our press is swallowed; everything else goes to the game.

The frets are all taken on this screen (Submit, Back, Find, More Info, Next Instrument), and
Start opens customisation. Select does nothing there.

## Selecting

`SongList` feeds a virtual list. Rows whose `GetPrefabAt(i)` is `_songPrefab` are songs; the
rest are headers, sections and playlists. `NavGroup.SelectElement(row)` moves the highlight
like the game does, so the preview and info panel follow.

## Building without the game

The plugin refers to the game's classes by name, so the compiler only needs their outline:
`stubs/` declares the few members used. After changing `RandomSong.cs` to use more of the
game, add those there; the real signatures are in the installed `BepInEx/interop/*.dll`.
The IL is identical to a build against the real interop files (checked on 27382270).
