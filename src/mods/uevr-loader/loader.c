// uevr-loader: a version.dll proxy that loads UEVR into an Unreal game once engine startup
// is done - no external injector, no timers.
//
// Load sequence (the same calls UEVR's injector makes, from inside the process):
//   1. openvr_api.dll                               (the runtime UEVR's backend uses)
//   2. UEVRPluginNullifier.dll, then its nullify()  (disables the engine's own VR plugins)
//   3. UEVRBackend.dll
// All three come from the "uevr" folder next to the game exe. Every step is logged to
// uevr_loader.log next to the exe; a missing file stops the sequence with a logged reason.
// Without a headset it stops after the first, and the game stays flat.
//
// When: once Unreal restarts its render thread at the main menu (see wait_for_engine_startup).
// UEVR hooks the game's D3D device and engine; loaded during startup, the game freezes
// (seen: at the first presented frame, and sometimes right after the loading screen).
#include <windows.h>
#include <tlhelp32.h>
#include <stdarg.h>
#include <stdio.h>
#include <wchar.h>

static wchar_t g_dir[MAX_PATH];  // the exe's folder, with trailing backslash
static FILE *g_log;

static void logf_(const char *fmt, ...) {
    if (!g_log) return;
    SYSTEMTIME t;
    GetLocalTime(&t);
    fprintf(g_log, "%02d:%02d:%02d.%03d ", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    va_list a;
    va_start(a, fmt);
    vfprintf(g_log, fmt, a);
    va_end(a);
    fputc('\n', g_log);
    fflush(g_log);
}

static void path_in(wchar_t *out, const wchar_t *sub) {
    lstrcpyW(out, g_dir);
    lstrcatW(out, sub);
}

// --- startup watch: Unreal's thread names ------------------------------------------------

// Seen in MW5 Mercenaries (UE 4.26), via thread names:
//   ~10 s  SlateLoadingThread<n> starts (startup loading screen), ends ~13 s
//   ~25 s  the render thread is restarted: "RenderThread 0" is replaced by "RenderThread 1",
//          as the main menu appears
// Loading UEVR after the loading screen ended but before the restart froze the game in 1 of 2
// launches; loading at the main menu is where UEVR is known to work.

// True if a thread of this process has a name starting with prefix (and, if suffix_not is
// non-zero, the rest of the name is not suffix_not).
static int thread_named(const wchar_t *prefix, const wchar_t *suffix_not) {
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
    if (snap == INVALID_HANDLE_VALUE) return 0;
    THREADENTRY32 te = {.dwSize = sizeof te};
    size_t n = wcslen(prefix);
    int found = 0;
    for (BOOL ok = Thread32First(snap, &te); ok && !found; ok = Thread32Next(snap, &te)) {
        if (te.th32OwnerProcessID != GetCurrentProcessId()) continue;
        HANDLE t = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, FALSE, te.th32ThreadID);
        if (!t) continue;
        PWSTR name = NULL;
        if (SUCCEEDED(GetThreadDescription(t, &name)) && name) {
            found = wcsncmp(name, prefix, n) == 0 && !(suffix_not && wcscmp(name + n, suffix_not) == 0);
            LocalFree(name);
        }
        CloseHandle(t);
    }
    CloseHandle(snap);
    return found;
}

// Poll (there is no event for another thread starting, ending or being renamed).
static void wait_for_engine_startup(void) {
    while (!thread_named(L"RenderThread ", NULL)) Sleep(100);
    logf_("render thread started");
    while (!thread_named(L"RenderThread ", L"0")) Sleep(100);
    logf_("render thread restarted (main menu)");
}

static HMODULE load(const wchar_t *name) {
    wchar_t p[MAX_PATH];
    path_in(p, L"uevr\\");
    lstrcatW(p, name);
    if (GetFileAttributesW(p) == INVALID_FILE_ATTRIBUTES) {
        logf_("MISSING %ls", p);
        return NULL;
    }
    HMODULE m = LoadLibraryW(p);
    logf_("%s %ls (error %lu)", m ? "loaded" : "FAILED", name, m ? 0 : GetLastError());
    return m;
}

// --- keep UEVR off XInput ----------------------------------------------------------------

// UEVR hooks XInputGetState/SetState in xinput1_4.dll and xinput1_3.dll (to feed VR
// controllers to the game as a gamepad). Under Proton this froze the game in 2 of ~8 launches:
// the jump stubs safetyhook writes for those hooks were left non-executable while the game
// thread was calling XInput, so it faulted in a loop (seen with gdb: rip in a rw- page of
// stubs jumping into UEVRBackend). The gamepad here comes from Steam Input, not VR
// controllers, so UEVR is told the XInput DLLs aren't loaded: it looks them up with
// GetModuleHandleA, gives up after 10 s and logs "Failed to find xinput1_4.dll".
static HMODULE(WINAPI *g_get_module_a)(LPCSTR);

static HMODULE WINAPI get_module_no_xinput(LPCSTR name) {
    if (name && (lstrcmpiA(name, "xinput1_4.dll") == 0 || lstrcmpiA(name, "xinput1_3.dll") == 0))
        return NULL;
    return g_get_module_a(name);
}

// Point module m's import of dll!fn at repl; returns the old target (NULL if not imported).
static void *patch_import(HMODULE m, const char *dll, const char *fn, void *repl) {
    BYTE *base = (BYTE *)m;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    IMAGE_DATA_DIRECTORY dir = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    for (IMAGE_IMPORT_DESCRIPTOR *d = (IMAGE_IMPORT_DESCRIPTOR *)(base + dir.VirtualAddress); d->Name; d++) {
        if (lstrcmpiA((char *)(base + d->Name), dll) != 0) continue;
        IMAGE_THUNK_DATA *names = (IMAGE_THUNK_DATA *)(base + d->OriginalFirstThunk);
        IMAGE_THUNK_DATA *slots = (IMAGE_THUNK_DATA *)(base + d->FirstThunk);
        for (; names->u1.AddressOfData; names++, slots++) {
            if (IMAGE_SNAP_BY_ORDINAL(names->u1.Ordinal)) continue;
            IMAGE_IMPORT_BY_NAME *ibn = (IMAGE_IMPORT_BY_NAME *)(base + names->u1.AddressOfData);
            if (lstrcmpA((char *)ibn->Name, fn) != 0) continue;
            DWORD old;
            if (!VirtualProtect(&slots->u1.Function, sizeof(void *), PAGE_READWRITE, &old)) return NULL;
            void *prev = (void *)slots->u1.Function;
            slots->u1.Function = (ULONG_PTR)repl;
            VirtualProtect(&slots->u1.Function, sizeof(void *), old, &old);
            return prev;
        }
    }
    return NULL;
}

// OpenVR's own quick check, which doesn't start VR.
static int headset_is_there(HMODULE openvr) {
    FARPROC present = GetProcAddress(openvr, "VR_IsHmdPresent");
    if (!present) {
        logf_("openvr_api has no VR_IsHmdPresent export");
        return 0;
    }
    return ((unsigned char (*)(void))present)() != 0;
}

static DWORD WINAPI run(LPVOID unused) {
    (void)unused;
    wait_for_engine_startup();
    HMODULE openvr = load(L"openvr_api.dll");
    if (!openvr) return 1;
    if (!headset_is_there(openvr)) {
        logf_("no headset: not loading UEVR");
        return 0;
    }
    logf_("headset found");
    HMODULE n = load(L"UEVRPluginNullifier.dll");
    if (!n) return 1;
    FARPROC nullify = GetProcAddress(n, "nullify");
    if (nullify) {
        ((void (*)(void))nullify)();
        logf_("VR plugins nullified");
    } else {
        logf_("nullifier has no nullify export");
    }
    HMODULE backend = load(L"UEVRBackend.dll");
    if (!backend) return 1;
    // Its XInput hooks start after ~120 presented frames (UEVR's D3D warm-up), so patching
    // right after the load is in time.
    *(void **)&g_get_module_a = patch_import(backend, "KERNEL32.dll", "GetModuleHandleA", (void *)get_module_no_xinput);
    logf_(g_get_module_a ? "UEVR kept off XInput" : "WARNING: could not keep UEVR off XInput");
    logf_("done");
    return 0;
}

// --- version.dll proxy: forward every export to the system's version.dll -----------------

static HMODULE g_real;

static FARPROC real(const char *name) {
    if (!g_real) {
        wchar_t p[MAX_PATH];
        GetSystemDirectoryW(p, MAX_PATH);
        lstrcatW(p, L"\\version.dll");
        g_real = LoadLibraryW(p);
    }
    return g_real ? GetProcAddress(g_real, name) : NULL;
}

// Each proxy_<name> is exported as <name> by version.def.
#define FWD(ret, name, params, args)                                  \
    ret WINAPI proxy_##name params {                                  \
        typedef ret(WINAPI * fn_t) params;                            \
        fn_t real_fn = (fn_t)real(#name);                             \
        return real_fn ? real_fn args : (ret)0;                       \
    }

FWD(BOOL, GetFileVersionInfoA, (LPCSTR f, DWORD h, DWORD l, LPVOID d), (f, h, l, d))
FWD(BOOL, GetFileVersionInfoW, (LPCWSTR f, DWORD h, DWORD l, LPVOID d), (f, h, l, d))
FWD(BOOL, GetFileVersionInfoExA, (DWORD fl, LPCSTR f, DWORD h, DWORD l, LPVOID d), (fl, f, h, l, d))
FWD(BOOL, GetFileVersionInfoExW, (DWORD fl, LPCWSTR f, DWORD h, DWORD l, LPVOID d), (fl, f, h, l, d))
FWD(DWORD, GetFileVersionInfoSizeA, (LPCSTR f, LPDWORD h), (f, h))
FWD(DWORD, GetFileVersionInfoSizeW, (LPCWSTR f, LPDWORD h), (f, h))
FWD(DWORD, GetFileVersionInfoSizeExA, (DWORD fl, LPCSTR f, LPDWORD h), (fl, f, h))
FWD(DWORD, GetFileVersionInfoSizeExW, (DWORD fl, LPCWSTR f, LPDWORD h), (fl, f, h))
FWD(BOOL, GetFileVersionInfoByHandle, (DWORD fl, HANDLE h, LPVOID *d, LPDWORD l), (fl, h, d, l))
FWD(DWORD, VerFindFileA, (DWORD fl, LPCSTR a, LPCSTR b, LPCSTR c, LPSTR d, PUINT e, LPSTR f, PUINT g), (fl, a, b, c, d, e, f, g))
FWD(DWORD, VerFindFileW, (DWORD fl, LPCWSTR a, LPCWSTR b, LPCWSTR c, LPWSTR d, PUINT e, LPWSTR f, PUINT g), (fl, a, b, c, d, e, f, g))
FWD(DWORD, VerInstallFileA, (DWORD fl, LPCSTR a, LPCSTR b, LPCSTR c, LPCSTR d, LPCSTR e, LPSTR f, PUINT g), (fl, a, b, c, d, e, f, g))
FWD(DWORD, VerInstallFileW, (DWORD fl, LPCWSTR a, LPCWSTR b, LPCWSTR c, LPCWSTR d, LPCWSTR e, LPWSTR f, PUINT g), (fl, a, b, c, d, e, f, g))
FWD(DWORD, VerLanguageNameA, (DWORD l, LPSTR s, DWORD n), (l, s, n))
FWD(DWORD, VerLanguageNameW, (DWORD l, LPWSTR s, DWORD n), (l, s, n))
FWD(BOOL, VerQueryValueA, (LPCVOID b, LPCSTR s, LPVOID *p, PUINT l), (b, s, p, l))
FWD(BOOL, VerQueryValueW, (LPCVOID b, LPCWSTR s, LPVOID *p, PUINT l), (b, s, p, l))

BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID unused) {
    (void)unused;
    if (reason != DLL_PROCESS_ATTACH) return TRUE;
    DisableThreadLibraryCalls(self);
    GetModuleFileNameW(NULL, g_dir, MAX_PATH);
    wchar_t *slash = wcsrchr(g_dir, L'\\');
    if (slash) slash[1] = 0;
    wchar_t p[MAX_PATH];
    path_in(p, L"uevr_loader.log");
    g_log = _wfopen(p, L"w");
    logf_("uevr-loader started");
    HANDLE t = CreateThread(NULL, 0, run, NULL, 0, NULL);
    if (t) CloseHandle(t);
    return TRUE;
}
