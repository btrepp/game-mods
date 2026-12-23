// STAGE TOUR: press Select (Share on a PlayStation guitar) in the song list to jump to a random song.
//
// It only moves the highlight, through the game's own list selection. It never starts a
// song and never touches scores, saves or the network.
//
// It must not register new IL2CPP classes or turn managed delegates into game ones: with
// BepInEx 6 build 793 either one crashes the Linux build (see FINDINGS.md). So it only
// hooks methods the game already calls.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using BepInEx;
using BepInEx.Configuration;
using BepInEx.Logging;
using BepInEx.Unity.IL2CPP;
using BepInEx.Unity.IL2CPP.Hook;
using HarmonyLib;
using Il2CppInterop.Common;
using Il2CppInterop.Runtime;
using RebirthClient.Common.Input;
using RebirthClient.Common.Menu;
using RebirthClient.Common.Menu.Pages;
using RebirthClient.Menu.MusicLibrary;

namespace StageTourRandomSong;

[BepInPlugin("stage-tour-random-song", "Random Song", "0.1.0")]
public sealed class Plugin : BasePlugin
{
    internal static ManualLogSource Out;
    internal static ConfigEntry<MenuAction> Button;

    public override void Load()
    {
        Out = Log;
        Button = Config.Bind("Controls", "Button", MenuAction.Select,
            "Press this in the song list to jump to a random song. The game already uses the five frets there.");
        new Harmony("stage-tour-random-song").PatchAll(typeof(Library));
        MenuPress.Install();
        Log.LogInfo($"Ready: press {Button.Value} in the song list");
    }
}

/// The song list on screen, if any.
[HarmonyPatch(typeof(MusicLibrary))]
internal static class Library
{
    internal static MusicLibrary Open;

    [HarmonyPostfix, HarmonyPatch("OnEnable")]
    private static void Opened(MusicLibrary __instance)
    {
        Open = __instance;
        Jump.StartOver();
    }

    [HarmonyPostfix, HarmonyPatch("OnDisable")]
    private static void Closed() => Open = null;
}

/// Every menu button press, before the current page handles it.
///
/// A native detour instead of a Harmony patch: the press arrives as a pointer to a game
/// struct, so read its two fields in place.
internal static unsafe class MenuPress
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Handler(IntPtr self, int player, byte* input, IntPtr method);

    private static INativeDetour _detour;
    private static Handler _hook, _original;
    private static int _action, _state;

    internal static void Install()
    {
        _action = Offset("NativeFieldInfoPtr_Action");
        _state = Offset("NativeFieldInfoPtr_State");
        var method = typeof(PageManager).GetMethod(nameof(PageManager.HandleMenuAction));
        var info = (IntPtr)Il2CppInteropUtils.GetIl2CppMethodInfoPointerFieldForGeneratedMethod(method).GetValue(null);
        _hook = OnPress;
        _detour = INativeDetour.CreateAndApply(*(IntPtr*)info, _hook, out _original);
    }

    /// Field offset in the unboxed struct: IL2CPP counts from the two-pointer object header.
    private static int Offset(string field) =>
        (int)IL2CPP.il2cpp_field_get_offset((IntPtr)AccessTools.Field(typeof(MenuInput), field).GetValue(null))
        - 2 * IntPtr.Size;

    private static void OnPress(IntPtr self, int player, byte* input, IntPtr method)
    {
        var ours = false;
        var (action, state) = ((MenuAction)input[_action], *(MenuInputState*)(input + _state));
        Guard.Run(() => ours = Ours(action, state));
        if (ours) Guard.Run(() => Jump.ToRandomSong(Library.Open._songList));
        else _original(self, player, input, method);
    }

    /// Our button, pressed while the song list itself has focus (not Find or More Info).
    private static bool Ours(MenuAction action, MenuInputState state) =>
        action == Plugin.Button.Value && state == MenuInputState.Press
        && Library.Open is not null && Library.Open._page.IsCurrentPage && Library.Open._songList.NavGroup.Focused;
}

/// Picks a random row and selects it the way the game does.
internal static class Jump
{
    private static readonly Random Rng = new();
    private static readonly HashSet<int> Seen = new();
    private static (int rows, string search, SongAttributeKey sort) _pool;

    /// Forget what has come up: each visit to the song list is a new shuffle.
    internal static void StartOver() => Seen.Clear();

    internal static void ToRandomSong(SongList list)
    {
        var songs = SongRows(list);
        if (songs.Count == 0) return;

        var pool = (songs.Count, list._searching?.Argument ?? "", new SongAttributeKey((int)SongList.Sort));
        if (!pool.Equals(_pool)) { Seen.Clear(); _pool = pool; }

        var current = list.NavGroup.SelectedElement;
        var left = songs.FindAll(row => !Seen.Contains(row) && row != current);
        if (left.Count == 0)
        {
            Seen.Clear();
            left = songs.FindAll(row => row != current);
        }
        if (left.Count == 0) return;

        var pick = left[Rng.Next(left.Count)];
        Seen.Add(pick);
        list.NavGroup.SelectElement(pick, true, SelectionOrigin.Programmatically);
        Plugin.Out.LogInfo($"Row {pick}: {MusicLibrary._selectedSongId} ({Seen.Count} of {songs.Count})");
    }

    /// Rows that are songs: the list also holds headers, sections and playlists.
    private static List<int> SongRows(SongList list)
    {
        var rows = new List<int>();
        var song = list._songPrefab.Pointer;
        var count = list.RebirthClient_Common_Menu_IDynamicNavProvider_GetItemCount();
        for (var i = 0; i < count; i++)
            if (list.RebirthClient_Common_Menu_IDynamicNavProvider_GetPrefabAt(i)?.Pointer == song) rows.Add(i);
        return rows;
    }
}

internal readonly record struct SongAttributeKey(int Value);

internal static class Guard
{
    /// An exception must never escape into the game's own call.
    internal static void Run(Action body)
    {
        try { body(); }
        catch (Exception e) { Plugin.Out.LogError(e); }
    }
}
