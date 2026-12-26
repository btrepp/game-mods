// steam-input-bridge (prototype): a replacement xinput1_4.dll that makes a game a
// native Steam Input game while the game keeps reading an ordinary Xbox pad.
//
//   Steam Controller -> Steam (action manifest: named actions, action sets)
//                    -> this DLL reads the actions -> XInput state for pad 0
//
// Per game, in %LOCALAPPDATA%/steam-input-bridge/<appid>/, or else in controller_config/ in the
// game's folder (Steam reads some of these itself, and it doesn't see what's layered over that):
//   game_actions_<appid>.vdf   the action manifest (+ its default layouts)
//   xinput_bridge.txt          "set <ActionSet>" (the first is the default),
//                              "state <game state> <ActionSet>",
//                              "vr-layer <ActionSetLayer>" (activated while UEVR runs
//                              in the game, for controls that must work unseen) and
//                              "<Action> <target>" lines; targets: A B X Y LB RB
//                              LT RT L3 R3 BACK START DUP DDOWN DLEFT DRIGHT LS RS,
//                              "game <GameAction>" (a button calls the game's own
//                              pressed/released handlers) or "game-axes <AxisX> <AxisY>
//                              <scaleX> <scaleY>" (an analog/mouse action feeds two of
//                              the game's axis handlers every frame); see unreal.c
// Game state: a mod (e.g. a UE4SS script) writes one word to steam_input_state.txt
// next to the executable; the bridge activates the set its "state" line names.
// Other pads, and pad 0 when Steam Input isn't active, go to the real XInput.
// Logs to steam_input_bridge.log next to the executable.
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "unreal.h"

// --- XInput types (ABI-identical to xinput.h) ---------------------------------
typedef struct { WORD wButtons; BYTE bLeftTrigger, bRightTrigger; SHORT sThumbLX, sThumbLY, sThumbRX, sThumbRY; } XGamepad;
typedef struct { DWORD dwPacketNumber; XGamepad Gamepad; } XState;
typedef struct { WORD wLeftMotorSpeed, wRightMotorSpeed; } XVibration;
typedef struct { BYTE Type, SubType; WORD Flags; XGamepad Gamepad; XVibration Vibration; } XCaps;

typedef DWORD (WINAPI *GetStateFn)(DWORD, XState*);
typedef DWORD (WINAPI *SetStateFn)(DWORD, XVibration*);
typedef DWORD (WINAPI *GetCapsFn)(DWORD, DWORD, XCaps*);
typedef void (WINAPI *EnableFn)(BOOL);
typedef DWORD (WINAPI *GenericFn)(DWORD, DWORD, void*);

static struct { HMODULE dll; GetStateFn get_state, get_state_ex; SetStateFn set_state; GetCapsFn get_caps; EnableFn enable; GenericFn battery, keystroke; } real;

// --- Steam Input flat API -------------------------------------------------------
typedef uint64_t Handle;
typedef struct { bool state, active; } DigitalData;
typedef struct { int mode; float x, y; bool active; } AnalogData;
static struct {
    void* si;
    bool (*init)(void*, bool);
    bool (*set_manifest)(void*, const char*);
    void (*run_frame)(void*, bool);
    Handle (*set_handle)(void*, const char*);
    Handle (*digital_handle)(void*, const char*);
    Handle (*analog_handle)(void*, const char*);
    int (*connected)(void*, Handle*);
    void (*activate)(void*, Handle, Handle);
    Handle (*current_set)(void*, Handle);
    DigitalData (*digital)(void*, Handle, Handle);
    AnalogData (*analog)(void*, Handle, Handle);
    void (*vibrate)(void*, Handle, unsigned short, unsigned short); // optional
    void (*activate_layer)(void*, Handle, Handle);                    // optional
} api;

// --- Mapping ---------------------------------------------------------------------
typedef enum { T_BUTTON, T_LT, T_RT, T_LS, T_RS, T_GAME, T_GAME_AXES } TargetKind;
typedef struct {
    char action[64];
    TargetKind kind;
    WORD bit;
    Handle digital, analog;
    // game targets
    char game[2][64];
    float scale[2];
    UHandler press, release, axis[2];
    int gen;   // ue_generation() the handlers were resolved for
    bool down;
} Mapping;
// Steam allows 256 digital and 24 analog actions per game (STEAM_INPUT_MAX_*_ACTIONS).
#define MAX_MAPS 280
static Mapping maps[MAX_MAPS];
static int map_count;
typedef struct { char name[64]; Handle handle; } ActionSet;
static ActionSet sets[16];
static int set_count;
typedef struct { char state[64]; int set; } StateRule;
static StateRule rules[32];
static int rule_count;
static int current_set;       // index into sets
static ActionSet vr_layer;    // from "vr-layer"; empty name = none
static char state_path[MAX_PATH], bind_path[MAX_PATH];

static FILE* logf;
static int state;          // 0 = not tried, 1 = active, -1 = gave up
static DWORD attempts, packet;
static char config[MAX_PATH]; // the folder with the manifest, layouts and mapping

void say(const char* fmt, ...) {
    if (!logf) return;
    va_list ap;
    va_start(ap, fmt);
    vfprintf(logf, fmt, ap);
    va_end(ap);
    fputc('\n', logf);
    fflush(logf);
}

static bool parse_target(const char* t, Mapping* m) {
    static const struct { const char* name; TargetKind kind; WORD bit; } table[] = {
        { "DUP", T_BUTTON, 0x0001 }, { "DDOWN", T_BUTTON, 0x0002 }, { "DLEFT", T_BUTTON, 0x0004 },
        { "DRIGHT", T_BUTTON, 0x0008 }, { "START", T_BUTTON, 0x0010 }, { "BACK", T_BUTTON, 0x0020 },
        { "L3", T_BUTTON, 0x0040 }, { "R3", T_BUTTON, 0x0080 }, { "LB", T_BUTTON, 0x0100 },
        { "RB", T_BUTTON, 0x0200 }, { "A", T_BUTTON, 0x1000 }, { "B", T_BUTTON, 0x2000 },
        { "X", T_BUTTON, 0x4000 }, { "Y", T_BUTTON, 0x8000 }, { "LT", T_LT, 0 }, { "RT", T_RT, 0 },
        { "LS", T_LS, 0 }, { "RS", T_RS, 0 },
    };
    for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++) {
        if (_stricmp(t, table[i].name) == 0) { m->kind = table[i].kind; m->bit = table[i].bit; return true; }
    }
    return false;
}

static int find_set(const char* name) {
    for (int i = 0; i < set_count; i++) if (strcmp(sets[i].name, name) == 0) return i;
    return -1;
}

static void add_rule(const char* line) {
    char st[64], set[64];
    if (rule_count >= 32 || sscanf(line, "state %63s %63s", st, set) != 2) return;
    int i = find_set(set);
    if (i < 0 && set_count < 16) { i = set_count; snprintf(sets[set_count++].name, 64, "%s", set); }
    if (i < 0) return;
    snprintf(rules[rule_count].state, 64, "%s", st);
    rules[rule_count++].set = i;
}

static unsigned long app_id(void) {
    const char* id = getenv("SteamAppId");
    return id ? strtoul(id, NULL, 10) : 0;
}

static bool is_there(const char* path) { return GetFileAttributesA(path) != INVALID_FILE_ATTRIBUTES; }

static void up(char* path) {
    char* s = strrchr(path, '\\');
    if (s) *s = 0;
}

static void find_config(const char* exe) {
    const char* local = getenv("LOCALAPPDATA");
    snprintf(config, sizeof(config), "%s\\steam-input-bridge\\%lu", local ? local : "", app_id());
    if (local && is_there(config)) return;
    // Three levels above <game>\<Project>\Binaries\Win64\game.exe for Unreal games, or else
    // the exe's own folder.
    char game[MAX_PATH];
    snprintf(game, sizeof(game), "%s", exe);
    for (int i = 0; i < 4; i++) up(game);
    snprintf(config, sizeof(config), "%s\\controller_config", game);
    if (is_there(config)) return;
    snprintf(game, sizeof(game), "%s", exe);
    up(game);
    snprintf(config, sizeof(config), "%s\\controller_config", game);
}

static void load_mapping(void) {
    char path[MAX_PATH];
    snprintf(path, sizeof(path), "%s\\xinput_bridge.txt", config);
    FILE* f = fopen(path, "r");
    if (!f) { say("no mapping file %s", path); return; }
    char line[256], a[64], t[64];
    while (fgets(line, sizeof(line), f)) {
        if (line[0] == '#' || sscanf(line, "%63s %63s", a, t) != 2) continue;
        if (strcmp(a, "set") == 0) { if (find_set(t) < 0 && set_count < 16) snprintf(sets[set_count++].name, 64, "%s", t); continue; }
        if (strcmp(a, "state") == 0) { add_rule(line); continue; }
        if (strcmp(a, "vr-layer") == 0) { snprintf(vr_layer.name, 64, "%s", t); continue; }
        if (map_count == MAX_MAPS) { say("more than %d actions: ignoring %s and the rest", MAX_MAPS, a); break; }
        Mapping* m = &maps[map_count];
        memset(m, 0, sizeof(*m));
        snprintf(m->action, sizeof(m->action), "%s", a);
        if (strcmp(t, "game") == 0) {
            m->kind = T_GAME;
            if (sscanf(line, "%*s %*s %63s", m->game[0]) == 1) map_count++;
        } else if (strcmp(t, "game-axes") == 0) {
            m->kind = T_GAME_AXES;
            m->scale[0] = m->scale[1] = 1.0f;
            if (sscanf(line, "%*s %*s %63s %63s %f %f", m->game[0], m->game[1], &m->scale[0], &m->scale[1]) >= 2) map_count++;
        } else if (parse_target(t, m)) map_count++;
        else say("unknown target %s for %s", t, a);
    }
    fclose(f);
    if (set_count == 0) snprintf(sets[set_count++].name, 64, "Gameplay");
    say("mapping: %d actions, %d sets (default %s), %d state rules", map_count, set_count, sets[0].name, rule_count);
}

static bool load_steam(void) {
    HMODULE h = GetModuleHandleA("steam_api64.dll");
    if (!h) return false;
    void* (*get)(void) = (void* (*)(void))GetProcAddress(h, "SteamAPI_SteamInput_v006");
    *(FARPROC*)&api.init = GetProcAddress(h, "SteamAPI_ISteamInput_Init");
    *(FARPROC*)&api.set_manifest = GetProcAddress(h, "SteamAPI_ISteamInput_SetInputActionManifestFilePath");
    *(FARPROC*)&api.run_frame = GetProcAddress(h, "SteamAPI_ISteamInput_RunFrame");
    *(FARPROC*)&api.set_handle = GetProcAddress(h, "SteamAPI_ISteamInput_GetActionSetHandle");
    *(FARPROC*)&api.digital_handle = GetProcAddress(h, "SteamAPI_ISteamInput_GetDigitalActionHandle");
    *(FARPROC*)&api.analog_handle = GetProcAddress(h, "SteamAPI_ISteamInput_GetAnalogActionHandle");
    *(FARPROC*)&api.connected = GetProcAddress(h, "SteamAPI_ISteamInput_GetConnectedControllers");
    *(FARPROC*)&api.activate = GetProcAddress(h, "SteamAPI_ISteamInput_ActivateActionSet");
    *(FARPROC*)&api.current_set = GetProcAddress(h, "SteamAPI_ISteamInput_GetCurrentActionSet");
    *(FARPROC*)&api.digital = GetProcAddress(h, "SteamAPI_ISteamInput_GetDigitalActionData");
    *(FARPROC*)&api.analog = GetProcAddress(h, "SteamAPI_ISteamInput_GetAnalogActionData");
    *(FARPROC*)&api.vibrate = GetProcAddress(h, "SteamAPI_ISteamInput_TriggerVibration");
    *(FARPROC*)&api.activate_layer = GetProcAddress(h, "SteamAPI_ISteamInput_ActivateActionSetLayer");
    api.si = get ? get() : NULL;
    return api.si && api.init && api.set_manifest && api.run_frame && api.set_handle && api.digital_handle &&
           api.analog_handle && api.connected && api.activate && api.digital && api.analog;
}

// UEVR (a VR mod for Unreal games) is loaded into the game process, possibly late (at the
// main menu). Checked once a second; once loaded it stays.
static bool uevr_running(void) {
    static bool found;
    static int tick;
    if (!found && tick++ % 60 == 0 && GetModuleHandleA("UEVRBackend.dll")) {
        found = true;
        say("UEVR is loaded: activating layer %s", vr_layer.name);
    }
    return found;
}

// Try to switch Steam Input on: needs the game to have initialised the Steam API.
// Look up the action set and any action handles still missing; returns how many are missing.
// Right after SetInputActionManifestFilePath Steam may not have every action yet.
static int resolve(void) {
    int missing = 0;
    for (int i = 0; i < set_count; i++) {
        if (!sets[i].handle) sets[i].handle = api.set_handle(api.si, sets[i].name);
        if (!sets[i].handle) missing++;
    }
    if (vr_layer.name[0] && !vr_layer.handle) {
        vr_layer.handle = api.set_handle(api.si, vr_layer.name);  // layers share the set lookup
        if (!vr_layer.handle) missing++;
    }
    for (int i = 0; i < map_count; i++) {
        Mapping* m = &maps[i];
        if (m->digital || m->analog) continue;
        if (m->kind == T_BUTTON || m->kind == T_GAME) m->digital = api.digital_handle(api.si, m->action);
        else m->analog = api.analog_handle(api.si, m->action);
        if ((m->kind == T_LT || m->kind == T_RT) && !m->analog) m->digital = api.digital_handle(api.si, m->action);
        if (!m->digital && !m->analog) missing++;
    }
    return missing;
}

// Look for missing handles again about every 2 s (at 60 polls/s), and once, after a minute, name
// the ones still missing. Only call this with a controller connected: until then Steam has no
// handles to give, and one can be switched on at any time.
static void resolve_later(void) {
    static int polls, tries;
    static bool done;
    if (done || ++polls % 120) return;
    if (resolve() == 0) {
        done = true;
        say("all %d actions and %d sets resolved", map_count, set_count);
        for (int i = 0; i < set_count; i++) say("set %s = %llx", sets[i].name, (unsigned long long)sets[i].handle);
#ifdef BRIDGE_DEV
        for (int i = 0; i < map_count; i++)
            say("handle %s digital %llx analog %llx", maps[i].action, (unsigned long long)maps[i].digital, (unsigned long long)maps[i].analog);
#endif
        return;
    }
    if (++tries == 30) {
        for (int i = 0; i < set_count; i++)
            if (!sets[i].handle) say("action set not in manifest: %s", sets[i].name);
        for (int i = 0; i < map_count; i++)
            if (!maps[i].digital && !maps[i].analog) say("action not in manifest: %s", maps[i].action);
    }
}

// Called from a starter thread (so XInputGetCapabilities can report pad 0 before the game
// ever asks for its state) and from XInputGetState; `busy` keeps the two from overlapping.
static volatile LONG busy;
static void start_now(void) {
    if (state != 0 || InterlockedExchange(&busy, 1)) return;
    if (!load_steam()) { busy = 0; return; }
    char path[MAX_PATH];
    snprintf(path, sizeof(path), "%s\\game_actions_%lu.vdf", config, app_id());
    bool ok_init = api.init(api.si, false);
    bool ok = api.set_manifest(api.si, path);
    say("Steam Input Init=%d manifest(%s)=%d", ok_init, path, ok);
    if (!ok) { state = -1; busy = 0; return; }
    api.run_frame(api.si, false);
    int missing = resolve();
    say("%d sets + %d actions, %d unresolved%s", set_count, map_count, missing,
        missing ? " (retrying)" : "");
    state = 1;
    busy = 0;
}

static void try_start(void) {
    if (state == 0 && (attempts++ % 120) == 0) start_now();
}

static DWORD WINAPI starter(LPVOID unused) {
    (void)unused;
    for (int i = 0; i < 240 && state == 0; i++) { start_now(); Sleep(500); }
    if (state == 0) say("giving up: Steam API never became available");
    return 0;
}

static SHORT axis(float v) {
    if (v > 1.0f) v = 1.0f;
    if (v < -1.0f) v = -1.0f;
    return (SHORT)(v * 32767.0f);
}

// Every connected controller drives the one player: Steam can list a stale handle after a
// controller reconnects (it stays first, reporting nothing), so reading only the first pad
// loses all input. Digital: pressed on any pad. Analog: the active pad deflected furthest.
typedef struct { Handle h[16]; int n; } Pads;

static DigitalData digital_any(const Pads* p, Handle action) {
    DigitalData out = {false, false};
    for (int i = 0; i < p->n; i++) {
        DigitalData d = api.digital(api.si, p->h[i], action);
        out.state |= d.state; out.active |= d.active;
    }
    return out;
}

static AnalogData analog_max(const Pads* p, Handle action) {
    AnalogData out = {0, 0, 0, false};
    float best = -1;
    for (int i = 0; i < p->n; i++) {
        AnalogData d = api.analog(api.si, p->h[i], action);
        float mag = d.x * d.x + d.y * d.y;
        if (d.active && mag > best) { out = d; best = mag; }
    }
    return out;
}

// (Re)find the game handlers of a game target after the game re-exported its bindings.
static void resolve_game(Mapping* m) {
    if (m->gen == ue_generation()) return;
    m->gen = ue_generation();
    memset(&m->press, 0, sizeof(UHandler) * 4);
    bool ok;
    if (m->kind == T_GAME) {
        // Some actions are bound only on release (ToggleNightVision): either counts.
        bool pressed = ue_action(m->game[0], 0, &m->press);
        ok = ue_action(m->game[0], 1, &m->release) || pressed;
    } else {
        bool x = ue_axis(m->game[0], &m->axis[0]), y = ue_axis(m->game[1], &m->axis[1]);
        ok = x && y;
    }
    say("game target %s -> %s %s", m->action, m->game[0], ok ? "bound" : "not bound");
}

static void apply_game(Mapping* m, const Pads* pads) {
    resolve_game(m);
    if (m->kind == T_GAME) {
        bool now = digital_any(pads, m->digital).state;
#ifdef BRIDGE_DEV
        if (now != m->down) say("action %s %s", m->action, now ? "down" : "up");
#endif
        if (now && !m->down) ue_call(&m->press);
        if (!now && m->down) ue_call(&m->release);
        m->down = now;
        return;
    }
    AnalogData d = analog_max(pads, m->analog);
    if (!d.active) return;
    if (d.x != 0) ue_call_axis(&m->axis[0], d.x * m->scale[0]);
    if (d.y != 0) ue_call_axis(&m->axis[1], d.y * m->scale[1]);
}

static void apply(Mapping* m, const Pads* pads, XGamepad* g) {
    if (m->kind == T_GAME || m->kind == T_GAME_AXES) { apply_game(m, pads); return; }
    if (m->kind == T_BUTTON) {
        DigitalData dd = digital_any(pads, m->digital);
#ifdef BRIDGE_DEV
        if (dd.state != m->down) say("action %s %s (active %d)", m->action, dd.state ? "down" : "up", dd.active);
        m->down = dd.state;
#endif
        if (dd.state) g->wButtons |= m->bit;
        return;
    }
    if (m->kind == T_LS || m->kind == T_RS) {
        AnalogData d = analog_max(pads, m->analog);
        if (!d.active) return; // action not in the active set: leave the stick to the one that is
        if (m->kind == T_LS) { g->sThumbLX = axis(d.x); g->sThumbLY = axis(d.y); }
        else { g->sThumbRX = axis(d.x); g->sThumbRY = axis(d.y); }
        return;
    }
    float v = m->analog ? analog_max(pads, m->analog).x
                        : (digital_any(pads, m->digital).state ? 1.0f : 0.0f);
    BYTE b = (BYTE)(v < 0 ? 0 : (v > 1 ? 255 : v * 255.0f));
    BYTE* out = m->kind == T_LT ? &g->bLeftTrigger : &g->bRightTrigger;
    if (b > *out) *out = b; // several sets may map the same trigger
}

// Every ~quarter second: read the game state word and pick the action set for it.
static void follow_state(void) {
    static int tick;
    static char last[64];
    if (rule_count == 0 || tick++ % 15) return;
    char word[64] = "";
    FILE* f = fopen(state_path, "r");
    if (f) { if (fscanf(f, "%63s", word) != 1) word[0] = 0; fclose(f); }
    if (strcmp(word, last) == 0) return;
    snprintf(last, sizeof(last), "%s", word);
    int set = 0;
    for (int i = 0; i < rule_count; i++) if (strcmp(rules[i].state, word) == 0) { set = rules[i].set; break; }
    if (set != current_set) say("state %s -> set %s", word[0] ? word : "(none)", sets[set].name);
    current_set = set;
}

#ifdef BRIDGE_DEV
// Dev only (-DBRIDGE_DEV): steam_input_call.txt next to the exe holds lines
// "axis <fn hex> <object hex> <value>" (called every frame) or "action <fn hex> <object hex>"
// (called once per file change). For finding out how a game's input handlers behave.
static char call_path[MAX_PATH];
static struct { int axis; uintptr_t fn, obj; float value; } calls[8];
static int call_count;
static void dev_calls(void) {
    static int tick;
    static FILETIME last;
    if (tick++ % 15 == 0) {
        WIN32_FILE_ATTRIBUTE_DATA a;
        if (!GetFileAttributesExA(call_path, GetFileExInfoStandard, &a)) { call_count = 0; memset(&last, 0, sizeof(last)); }
        else if (CompareFileTime(&a.ftLastWriteTime, &last) != 0) {
            last = a.ftLastWriteTime;
            call_count = 0;
            FILE* f = fopen(call_path, "r");
            char kind[16];
            unsigned long long fn, obj;
            float v;
            while (f && call_count < 8 && fscanf(f, "%15s %llx %llx", kind, &fn, &obj) == 3) {
                bool axis = strcmp(kind, "axis") == 0;
                v = 0;
                if (axis && fscanf(f, "%f", &v) != 1) break;
                calls[call_count].axis = axis; calls[call_count].fn = fn; calls[call_count].obj = obj; calls[call_count].value = v;
                say("dev call %s fn=%llx obj=%llx v=%f (thread %lu)", kind, fn, obj, v, GetCurrentThreadId());
                if (!axis) ((void (*)(void*))(uintptr_t)fn)((void*)(uintptr_t)obj);
                call_count++;
            }
            if (f) fclose(f);
        }
    }
    for (int i = 0; i < call_count; i++)
        if (calls[i].axis) ((void (*)(void*, float))calls[i].fn)((void*)calls[i].obj, calls[i].value);
}
#endif

// Every 10 s: how often the game polled pad 0 and its longest gap (frame hitches show here).
static void poll_stats(void) {
    static ULONGLONG start, prev, worst;
    static int polls;
    ULONGLONG now = GetTickCount64();
    if (!start) start = prev = now;
    if (now - prev > worst) worst = now - prev;
    prev = now;
    polls++;
    if (now - start >= 10000) {
        say("polls %.0f/s, longest gap %llu ms", polls * 1000.0 / (double)(now - start), worst);
        start = now; polls = 0; worst = 0;
    }
}

// Latest XInputSetState for pad 0: left motor << 16 | right motor.
static volatile LONG rumble;

// Pad 0 from Steam actions (all Steam controllers merged); false only when Steam Input is not active.
static bool steam_state(XState* out) {
#ifdef BRIDGE_DEV
    dev_calls();
#endif
    if (state != 1) return false;
    poll_stats();
    api.run_frame(api.si, false);
    Pads pads = {{0}, 0};
    static int last_count = -1;
    static WORD last_buttons;
    int count = api.connected(api.si, pads.h);
    pads.n = count < 0 ? 0 : (count > 16 ? 16 : count);
    if (count != last_count) { say("controllers connected: %d", count); last_count = count; }
    XGamepad g;
    memset(&g, 0, sizeof(g));
    // No controller yet: still report pad 0 (neutral). Unreal only re-polls an empty slot
    // after a Windows device-change message, which never comes for Steam-hidden pads.
    if (count < 1) { out->Gamepad = g; out->dwPacketNumber = packet; return true; }
    resolve_later();
    follow_state();
    static int bind_tick;
    if (bind_tick++ % 15 == 0 && ue_load(bind_path)) say("game bindings reloaded (generation %d)", ue_generation());
    Handle set = sets[current_set].handle ? sets[current_set].handle : sets[0].handle;
#ifdef BRIDGE_DEV
    static Handle last_set = (Handle)-1;
    if (set != last_set) { say("activating set %llx for pad %llx", (unsigned long long)set, (unsigned long long)pads.h[pads.n - 1]); last_set = set; }
#endif
    // Steam drops an activation it gets before the layout is loaded ("No cached sticky
    // mapping in ActivateActionSet") and then ignores repeats of the same set, leaving the
    // layout's first set active. So check now and then, and if Steam has another set,
    // request a different one for one poll so the next request is a change again. Steam
    // takes a few polls to apply a change, so only check a set requested for 30 polls.
    static int held;
    static Handle held_set;
    Handle want = set;
    held = want == held_set ? held + 1 : 0;
    held_set = want;
    Handle other = 0;
    for (int i = 0; i < set_count && !other; i++) if (sets[i].handle && sets[i].handle != want) other = sets[i].handle;
    bool vr = vr_layer.handle && api.activate_layer && uevr_running();
    bool check = api.current_set && held >= 30 && held % 30 == 0;
    for (int i = 0; i < pads.n; i++) {
        Handle cur = check ? api.current_set(api.si, pads.h[i]) : 0;
        Handle req = set;
        if (cur && cur != want && other) {
            static int told;
            if (told++ < 20) say("Steam has set %llx, not %llx: re-requesting", (unsigned long long)cur, (unsigned long long)want);
            req = other;
        }
        api.activate(api.si, pads.h[i], req);
        if (vr) api.activate_layer(api.si, pads.h[i], vr_layer.handle);
    }
    for (int i = 0; i < map_count; i++) apply(&maps[i], &pads, &g);
    // Rumble the game asked for (XInputSetState, any thread), sent from this thread.
    static LONG sent = -1;
    LONG want_rumble = rumble;
    if (want_rumble != sent && api.vibrate) {
        for (int i = 0; i < pads.n; i++)
            api.vibrate(api.si, pads.h[i], (unsigned short)(want_rumble >> 16), (unsigned short)(want_rumble & 0xffff));
        sent = want_rumble;
    }
    if (g.wButtons != last_buttons) { say("buttons %04x at %llu", g.wButtons, GetTickCount64() % 100000); last_buttons = g.wButtons; }
#ifdef BRIDGE_DEV
    static XGamepad prev;
    if (memcmp(&g, &prev, sizeof(g)) != 0) {
        say("pad b=%04x lt=%u rt=%u lx=%d ly=%d rx=%d ry=%d at %llu", g.wButtons, g.bLeftTrigger, g.bRightTrigger,
            g.sThumbLX, g.sThumbLY, g.sThumbRX, g.sThumbRY, GetTickCount64() % 100000);
        prev = g;
    }
#endif
    if (memcmp(&g, &out->Gamepad, sizeof(g)) != 0) packet++;
    out->dwPacketNumber = packet;
    out->Gamepad = g;
    return true;
}

static void load_real(void) {
    char sys[MAX_PATH];
    GetSystemDirectoryA(sys, MAX_PATH);
    strncat(sys, "\\xinput1_4.dll", MAX_PATH - strlen(sys) - 1);
    real.dll = LoadLibraryA(sys);
    if (!real.dll) { say("could not load real %s", sys); return; }
    real.get_state = (GetStateFn)GetProcAddress(real.dll, "XInputGetState");
    real.get_state_ex = (GetStateFn)GetProcAddress(real.dll, (LPCSTR)(ULONG_PTR)100);
    real.set_state = (SetStateFn)GetProcAddress(real.dll, "XInputSetState");
    real.get_caps = (GetCapsFn)GetProcAddress(real.dll, "XInputGetCapabilities");
    real.enable = (EnableFn)GetProcAddress(real.dll, "XInputEnable");
    real.battery = (GenericFn)GetProcAddress(real.dll, "XInputGetBatteryInformation");
    real.keystroke = (GenericFn)GetProcAddress(real.dll, "XInputGetKeystroke");
}

// --- Exports (ordinals match the real xinput1_4.dll: see xinput1_4.def) ------------
#define FIRST_CALL(name) do { static bool seen; if (!seen) { seen = true; say("first call: %s", name); } } while (0)

#ifdef BRIDGE_DEV
// Log each distinct caller of an export once (which code polls the pad, from which thread).
static void note_caller(const char* fn, DWORD user, void* ret) {
    static void* seen[32];
    static int n;
    for (int i = 0; i < n; i++) if (seen[i] == ret) return;
    if (n < 32) seen[n++] = ret;
    HMODULE m = NULL;
    char name[MAX_PATH] = "?";
    if (GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCSTR)ret, &m))
        GetModuleFileNameA(m, name, sizeof(name));
    say("caller %s(user %lu) from %s+%llx thread %lu", fn, user, strrchr(name, '\\') ? strrchr(name, '\\') + 1 : name,
        (unsigned long long)((uintptr_t)ret - (uintptr_t)m), GetCurrentThreadId());
}
#define NOTE_CALLER(fn, user) note_caller(fn, user, __builtin_return_address(0))
#else
#define NOTE_CALLER(fn, user) ((void)0)
#endif

__declspec(dllexport) DWORD WINAPI XInputGetState(DWORD user, XState* s) {
    FIRST_CALL("XInputGetState");
    NOTE_CALLER("XInputGetState", user);
    if (user == 0) {
#ifdef BRIDGE_DEV
        { static int t; if (t++ % 60 == 0 && ue_load(bind_path)) say("game bindings loaded (dev, generation %d)", ue_generation()); }
#endif
        try_start();
        static XState last;
        if (steam_state(&last)) { *s = last; return ERROR_SUCCESS; }
    }
    DWORD r = real.get_state ? real.get_state(user, s) : ERROR_DEVICE_NOT_CONNECTED;
#ifdef BRIDGE_DEV
    static DWORD lastr[4] = {9, 9, 9, 9};
    static WORD lastb[4];
    if (user < 4 && (r != lastr[user] || (r == 0 && s->Gamepad.wButtons != lastb[user]))) {
        say("real pad %lu: %s buttons %04x", user, r == 0 ? "connected" : "absent", r == 0 ? s->Gamepad.wButtons : 0);
        lastr[user] = r; lastb[user] = r == 0 ? s->Gamepad.wButtons : 0;
    }
#endif
    return r;
}

// Ordinal 100: same as XInputGetState plus the Guide button (0x0400); many engines use it.
__declspec(dllexport) DWORD WINAPI XInputGetStateEx(DWORD user, XState* s) {
    FIRST_CALL("XInputGetStateEx");
    NOTE_CALLER("XInputGetStateEx", user);
    if (user == 0) {
        try_start();
        static XState last;
        if (steam_state(&last)) { *s = last; return ERROR_SUCCESS; }
    }
    if (real.get_state_ex) return real.get_state_ex(user, s);
    return real.get_state ? real.get_state(user, s) : ERROR_DEVICE_NOT_CONNECTED;
}

__declspec(dllexport) DWORD WINAPI XInputSetState(DWORD user, XVibration* v) {
    FIRST_CALL("XInputSetState");
    if (user == 0 && state == 1) {
        if (v) InterlockedExchange(&rumble, (LONG)(((DWORD)v->wLeftMotorSpeed << 16) | v->wRightMotorSpeed));
        return ERROR_SUCCESS;
    }
    return real.set_state ? real.set_state(user, v) : ERROR_DEVICE_NOT_CONNECTED;
}

__declspec(dllexport) DWORD WINAPI XInputGetCapabilities(DWORD user, DWORD flags, XCaps* c) {
    FIRST_CALL("XInputGetCapabilities");
    if (user == 0 && state == 1) {
        memset(c, 0, sizeof(*c));
        c->Type = 1;    // XINPUT_DEVTYPE_GAMEPAD
        c->SubType = 1; // XINPUT_DEVSUBTYPE_GAMEPAD
        c->Gamepad.wButtons = 0xF3FF;
        c->Gamepad.bLeftTrigger = c->Gamepad.bRightTrigger = 255;
        c->Gamepad.sThumbLX = c->Gamepad.sThumbLY = c->Gamepad.sThumbRX = c->Gamepad.sThumbRY = (SHORT)0xFFC0;
        return ERROR_SUCCESS;
    }
    return real.get_caps ? real.get_caps(user, flags, c) : ERROR_DEVICE_NOT_CONNECTED;
}

__declspec(dllexport) void WINAPI XInputEnable(BOOL enable) { if (real.enable) real.enable(enable); }

__declspec(dllexport) DWORD WINAPI XInputGetBatteryInformation(DWORD user, BYTE type, void* info) {
    return real.battery ? real.battery(user, type, info) : ERROR_DEVICE_NOT_CONNECTED;
}

__declspec(dllexport) DWORD WINAPI XInputGetKeystroke(DWORD user, DWORD reserved, void* ks) {
    return real.keystroke ? real.keystroke(user, reserved, ks) : ERROR_EMPTY;
}

BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID unused) {
    (void)unused;
    if (reason != DLL_PROCESS_ATTACH) return TRUE;
    char exe[MAX_PATH];
    GetModuleFileNameA(NULL, exe, MAX_PATH);
    char logpath[MAX_PATH];
    snprintf(logpath, sizeof(logpath), "%s", exe);
    char* slash = strrchr(logpath, '\\');
    if (slash) strcpy(slash + 1, "steam_input_bridge.log");
    logf = fopen(logpath, "w");
    find_config(exe);
#ifdef BRIDGE_DEV
    snprintf(call_path, sizeof(call_path), "%s", exe);
    { char* c = strrchr(call_path, '\\'); if (c) strcpy(c + 1, "steam_input_call.txt"); }
#endif
    snprintf(state_path, sizeof(state_path), "%s", exe);
    char* sl = strrchr(state_path, '\\');
    if (sl) strcpy(sl + 1, "steam_input_state.txt");
    snprintf(bind_path, sizeof(bind_path), "%s", state_path);
    sl = strrchr(bind_path, '\\');
    if (sl) strcpy(sl + 1, "steam_input_bind.txt");
    say("steam-input-bridge loaded into %s (files in %s)", exe, config);
    load_real();
    load_mapping();
    CloseHandle(CreateThread(NULL, 0, starter, NULL, 0, NULL));
    DisableThreadLibraryCalls(self);
    return TRUE;
}
