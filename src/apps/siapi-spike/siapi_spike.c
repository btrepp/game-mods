// Spike: can a mod make a non-API game a Steam Input API game?
// Inside the game: SteamInput()->Init(false), point it at our action manifest,
// then RunFrame + ActivateActionSet("Gameplay") every frame. Logs each step to
// siapi_spike.log in the game folder.
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include "../re-engine/API.h"

typedef void* (*SteamInputV006Fn)(void);
typedef bool (*InitFn)(void*, bool);
typedef bool (*SetManifestFn)(void*, const char*);
typedef void (*RunFrameFn)(void*, bool);
typedef uint64_t (*GetActionSetFn)(void*, const char*);
typedef int (*GetConnectedFn)(void*, uint64_t*);
typedef void (*ActivateFn)(void*, uint64_t, uint64_t);
typedef char* (*WineUnixNameFn)(const WCHAR*);

static FILE* logf;
static void* si;
static RunFrameFn run_frame;
static GetActionSetFn get_set;
static GetConnectedFn get_connected;
static ActivateFn activate;
static uint64_t gameplay;
static unsigned frames;
static int state; // 0 = waiting to set up, 1 = running, -1 = gave up

static void say(const char* fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vfprintf(logf, fmt, ap);
    va_end(ap);
    fputc('\n', logf);
    fflush(logf);
}

static void manifest_path(char* out, DWORD n) {
    GetModuleFileNameA(NULL, out, n);
    char* slash = strrchr(out, '\\');
    if (slash) *slash = 0;
    strncat(out, "\\controller_config\\game_actions_3357650.vdf", n - strlen(out) - 1);
}

static void setup(void) {
    HMODULE h = GetModuleHandleA("steam_api64.dll");
    if (!h) { say("frame %u: steam_api64.dll not loaded yet", frames); return; }
    SteamInputV006Fn get_si = (SteamInputV006Fn)GetProcAddress(h, "SteamAPI_SteamInput_v006");
    InitFn init = (InitFn)GetProcAddress(h, "SteamAPI_ISteamInput_Init");
    SetManifestFn set_manifest = (SetManifestFn)GetProcAddress(h, "SteamAPI_ISteamInput_SetInputActionManifestFilePath");
    run_frame = (RunFrameFn)GetProcAddress(h, "SteamAPI_ISteamInput_RunFrame");
    get_set = (GetActionSetFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetActionSetHandle");
    get_connected = (GetConnectedFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetConnectedControllers");
    activate = (ActivateFn)GetProcAddress(h, "SteamAPI_ISteamInput_ActivateActionSet");
    if (!get_si || !init || !set_manifest || !run_frame || !get_set || !get_connected || !activate) {
        say("missing exports"); state = -1; return;
    }
    si = get_si();
    if (!si) { say("frame %u: SteamInput_v006() = NULL (Steam API not initialised yet?)", frames); return; }
    char path[MAX_PATH] = {0};
    manifest_path(path, MAX_PATH);
    WineUnixNameFn to_unix = (WineUnixNameFn)GetProcAddress(GetModuleHandleA("kernel32.dll"), "wine_get_unix_file_name");
    const char* use = path;
    if (to_unix) {
        WCHAR wpath[MAX_PATH] = {0};
        MultiByteToWideChar(CP_ACP, 0, path, -1, wpath, MAX_PATH);
        char* unix_path = to_unix(wpath);
        if (unix_path) use = unix_path;
    }
    // Order test: manifest before Init, then Init, then manifest again.
    bool before = set_manifest(si, use);
    bool ok_init = init(si, false);
    bool after = set_manifest(si, use);
    say("frame %u: ISteamInput=%p manifest-before-Init=%d Init=%d manifest-after-Init=%d (%s)",
        frames, si, before, ok_init, after, use);
    state = 1;
}

static void tick(void) {
    run_frame(si, false);
    if (!gameplay) gameplay = get_set(si, "Gameplay");
    uint64_t pads[16] = {0};
    int n = get_connected(si, pads);
    for (int i = 0; i < n && i < 16; i++) activate(si, pads[i], gameplay);
    if (frames % 600 == 0) say("frame %u: connected=%d Gameplay set handle=%llu", frames, n, (unsigned long long)gameplay);
}

static void on_present(void) {
    frames++;
    if (state == 0 && frames >= 300 && frames % 60 == 0) setup();
    if (state == 1) tick();
}

__declspec(dllexport) bool reframework_plugin_initialize(const REFrameworkPluginInitializeParam* param) {
    logf = fopen("siapi_spike.log", "w");
    if (!logf) return false;
    say("siapi spike loaded");
    return param->functions->on_present(on_present);
}
