// pragmata-steam-input (prototype): make PRAGMATA a native Steam Input game.
// Registers controller_config/game_actions_3357650.vdf, reads the "Gameplay"
// actions every frame and turns them into a pad state (the game's own default
// buttons). Injecting that state into the game is the open step: see DESIGN.md.
// Logs to pragmata_steam_input.log in the game folder.
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include "vpad.h"

// --- Steam Input flat API (steam_api64.dll) ---------------------------------
typedef uint64_t Handle;
typedef struct { bool state; bool active; } DigitalData;
typedef struct { int mode; float x, y; bool active; } AnalogData;
typedef void* (*SteamInputFn)(void);
typedef bool (*InitFn)(void*, bool);
typedef bool (*SetManifestFn)(void*, const char*);
typedef void (*RunFrameFn)(void*, bool);
typedef Handle (*NameFn)(void*, const char*);
typedef int (*ConnectedFn)(void*, Handle*);
typedef void (*ActivateFn)(void*, Handle, Handle);
typedef DigitalData (*DigitalFn)(void*, Handle, Handle);
typedef AnalogData (*AnalogFn)(void*, Handle, Handle);

static struct {
    void* si;
    InitFn init; SetManifestFn set_manifest; RunFrameFn run_frame;
    NameFn set_handle, digital_handle, analog_handle;
    ConnectedFn connected; ActivateFn activate; DigitalFn digital; AnalogFn analog;
} api;

// --- Actions -> pad (game default buttons, via.hid.GamePadButton bits) -------
typedef enum { BUTTON, STICK_L, STICK_R, TRIGGER_L, TRIGGER_R } Kind;
typedef struct { const char* name; Kind kind; uint32_t bit; Handle handle; } Action;

static Action actions[] = {
    { "Jump", BUTTON, 32, 0 },        { "Item", BUTTON, 128, 0 },       { "Reload", BUTTON, 64, 0 },
    { "Interact", BUTTON, 16, 0 },    { "Partner", BUTTON, 256, 0 },    { "Dodge", BUTTON, 1024, 0 },
    { "Sprint", BUTTON, 4096, 0 },    { "AutoHack", BUTTON, 8192, 0 },  { "MainGadget", BUTTON, 1, 0 },
    { "SubGadget1", BUTTON, 8, 0 },   { "SubGadget2", BUTTON, 2, 0 },   { "SubGadget3", BUTTON, 4, 0 },
    { "Pause", BUTTON, 32768, 0 },    { "View", BUTTON, 16384, 0 },
    { "Move", STICK_L, 0, 0 },        { "Camera", STICK_R, 0, 0 },
    { "Aim", TRIGGER_L, 512, 0 },     { "Fire", TRIGGER_R, 2048, 0 },
};
#define ACTION_COUNT (sizeof(actions) / sizeof(actions[0]))

static FILE* logf;
static Handle gameplay;
static unsigned frames;
static int state; // 0 waiting, 1 running, -1 gave up

static void say(const char* fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vfprintf(logf, fmt, ap);
    va_end(ap);
    fputc('\n', logf);
    fflush(logf);
}

static bool load_api(void) {
    HMODULE h = GetModuleHandleA("steam_api64.dll");
    if (!h) return false;
    SteamInputFn get = (SteamInputFn)GetProcAddress(h, "SteamAPI_SteamInput_v006");
    api.init = (InitFn)GetProcAddress(h, "SteamAPI_ISteamInput_Init");
    api.set_manifest = (SetManifestFn)GetProcAddress(h, "SteamAPI_ISteamInput_SetInputActionManifestFilePath");
    api.run_frame = (RunFrameFn)GetProcAddress(h, "SteamAPI_ISteamInput_RunFrame");
    api.set_handle = (NameFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetActionSetHandle");
    api.digital_handle = (NameFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetDigitalActionHandle");
    api.analog_handle = (NameFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetAnalogActionHandle");
    api.connected = (ConnectedFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetConnectedControllers");
    api.activate = (ActivateFn)GetProcAddress(h, "SteamAPI_ISteamInput_ActivateActionSet");
    api.digital = (DigitalFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetDigitalActionData");
    api.analog = (AnalogFn)GetProcAddress(h, "SteamAPI_ISteamInput_GetAnalogActionData");
    api.si = get ? get() : NULL;
    return api.si && api.init && api.set_manifest && api.run_frame && api.set_handle &&
           api.digital_handle && api.analog_handle && api.connected && api.activate &&
           api.digital && api.analog;
}

static void manifest_path(char* out, DWORD n) {
    GetModuleFileNameA(NULL, out, n);
    char* slash = strrchr(out, '\\');
    if (slash) *slash = 0;
    strncat(out, "\\controller_config\\game_actions_3357650.vdf", n - strlen(out) - 1);
}

static void resolve_handles(void) {
    gameplay = api.set_handle(api.si, "Gameplay");
    for (size_t i = 0; i < ACTION_COUNT; i++) {
        Action* a = &actions[i];
        a->handle = a->kind == BUTTON ? api.digital_handle(api.si, a->name) : api.analog_handle(api.si, a->name);
        if (!a->handle) say("missing action handle: %s", a->name);
    }
}

static void setup(void) {
    if (!load_api()) { say("frame %u: Steam API not ready", frames); return; }
    char path[MAX_PATH] = {0};
    manifest_path(path, MAX_PATH);
    bool ok_init = api.init(api.si, false);
    bool ok_manifest = api.set_manifest(api.si, path);
    say("Init=%d manifest(%s)=%d", ok_init, path, ok_manifest);
    if (!ok_manifest) { state = -1; return; }
    api.run_frame(api.si, false);
    resolve_handles();
    say("Gameplay set=%llu", (unsigned long long)gameplay);
    state = 1;
}

// Read every action for one controller into the pad the game expects.
static PadState read_pad(Handle pad) {
    PadState p = {0};
    for (size_t i = 0; i < ACTION_COUNT; i++) {
        const Action* a = &actions[i];
        if (!a->handle) continue;
        if (a->kind == BUTTON) {
            if (api.digital(api.si, pad, a->handle).state) p.buttons |= a->bit;
            continue;
        }
        AnalogData d = api.analog(api.si, pad, a->handle);
        switch (a->kind) {
            case STICK_L: p.lx = d.x; p.ly = d.y; break;
            case STICK_R: p.rx = d.x; p.ry = d.y; break;
            case TRIGGER_L: p.lt = d.x; if (d.x > 0.5f) p.buttons |= a->bit; break;
            case TRIGGER_R: p.rt = d.x; if (d.x > 0.5f) p.buttons |= a->bit; break;
            case BUTTON: break;
        }
    }
    return p;
}

// Hand the state to the virtual pad; log button changes so a playtest shows the
// actions arriving.
static void inject(const PadState* p) {
    static PadState last;
    if (p->buttons != last.buttons) {
        say("frame %u: buttons=%u L(%.2f,%.2f) R(%.2f,%.2f) LT=%.2f RT=%.2f",
            frames, p->buttons, p->lx, p->ly, p->rx, p->ry, p->lt, p->rt);
    }
    last = *p;
    vpad_set(p);
}

static void tick(void) {
    api.run_frame(api.si, false);
    Handle pads[16] = {0};
    int n = api.connected(api.si, pads);
    if (n < 1) return;
    api.activate(api.si, pads[0], gameplay);
    PadState p = read_pad(pads[0]);
    inject(&p);
}

static void on_present(void) {
    frames++;
    if (state == 0 && frames >= 300 && frames % 60 == 0) setup();
    if (state == 1) tick();
}

__declspec(dllexport) bool reframework_plugin_initialize(const REFrameworkPluginInitializeParam* param) {
    logf = fopen("pragmata_steam_input.log", "w");
    if (!logf) return false;
    say("pragmata-steam-input loaded");
    if (!vpad_init(param, say)) return false;
    // Go/no-go test: with this file in the game folder, only the virtual pad's
    // test pattern runs, and the game stays out of native Steam Input mode.
    if (GetFileAttributesA("pragmata_steam_input_test.txt") != INVALID_FILE_ATTRIBUTES) {
        vpad_enable_test();
        return true;
    }
    return param->functions->on_present(on_present);
}
