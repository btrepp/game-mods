// See RebirthClient.Common.cs.
using System;
using Il2CppInterop.Runtime.InteropTypes;
using RebirthClient.Common.Menu;
using RebirthClient.Common.Menu.Pages;

namespace RebirthClient.Menu.MusicLibrary
{
    public class MusicLibrary : Il2CppObjectBase
    {
        public MusicLibrary(IntPtr p) : base(p) { }
        public static string _selectedSongId => throw null;
        public SongList _songList => throw null;
        public Page _page => throw null;
    }
    public class SearchContext : Il2CppObjectBase
    {
        public SearchContext(IntPtr p) : base(p) { }
        public string Argument => throw null;
    }
    public class SongList : Il2CppObjectBase
    {
        public SongList(IntPtr p) : base(p) { }
        public static RebirthCommon.Song.SongAttribute Sort => throw null;
        public virtual DynamicNavGroup NavGroup => throw null;
        public DynamicNavItem _songPrefab => throw null;
        public SearchContext _searching => throw null;
        public virtual int RebirthClient_Common_Menu_IDynamicNavProvider_GetItemCount() => throw null;
        public virtual DynamicNavItem RebirthClient_Common_Menu_IDynamicNavProvider_GetPrefabAt(int index) => throw null;
    }
}
