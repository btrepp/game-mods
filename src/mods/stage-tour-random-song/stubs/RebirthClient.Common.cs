// Hand-written outline of the game classes RandomSong.cs uses, so it compiles without the
// game. Names and signatures only; at run time the real ones (BepInEx/interop) are loaded.
// Enum values are compiled into the plugin, so they must match the game's.
using System;
using Il2CppInterop.Runtime.InteropTypes;

namespace RebirthClient.Common.Input
{
    public enum MenuAction : byte
    {
        Green, Red, Yellow, Blue, Orange, Start, Select, Up, Down, Left, Right,
        JumpUp, JumpDown, JumpStart, JumpEnd
    }
    public enum MenuInputState { Press, Hold, Repeat, Release }
    public sealed class MenuInput : Il2CppObjectBase { public MenuInput(IntPtr p) : base(p) { } }
}

namespace RebirthClient.Common.Menu
{
    public enum SelectionOrigin { Navigation, MouseHover, MouseScrollbar, Programmatically }
    public class DynamicNavItem : Il2CppObjectBase { public DynamicNavItem(IntPtr p) : base(p) { } }
    public class NavGroup : Il2CppObjectBase
    {
        public NavGroup(IntPtr p) : base(p) { }
        public bool Focused => throw null;
        public virtual int SelectedElement => throw null;
        public void SelectElement(int index, bool focus, SelectionOrigin selectionOrigin) => throw null;
    }
    public class DynamicNavGroup : NavGroup { public DynamicNavGroup(IntPtr p) : base(p) { } }
}

namespace RebirthClient.Common.Menu.Pages
{
    public class Page : Il2CppObjectBase
    {
        public Page(IntPtr p) : base(p) { }
        public bool IsCurrentPage => throw null;
    }
    public class PageManager : Il2CppObjectBase
    {
        public PageManager(IntPtr p) : base(p) { }
        public void HandleMenuAction(int playerIndex, ref RebirthClient.Common.Input.MenuInput input) => throw null;
    }
}
