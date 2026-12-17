// See vpad.h. Findings this relies on (DESIGN.md, Dec 2026):
// - DeviceSystem.linkDevice(userHash, via.hid.DummyDualSenseDevice) links a dummy
//   native pad to the player's app.hid.Device;
// - commands read that device's cached fields (<GamePadButtonDown> etc.), which we
//   write in a pre-hook on PlayerCommandUpdater.update.
#include <string.h>
#include "vpad.h"

#define PLAYER_USER 0x8E44Du        // the user hash the game's own code compares against
#define JUMP_HASH 2595772414u       // app.hid.PlayerInputCommand.JumpHash
#define BUTTON_A 32u                // via.hid.GamePadButton.RDown

typedef struct { uint8_t bytes[128]; bool exception_thrown; } InvokeRet;

static const REFrameworkSDKData* sdk;
static REFrameworkTDBHandle tdb;
static SayFn say;
static REFrameworkManagedObjectHandle device;
static REFrameworkMethodHandle m_is_down;
static REFrameworkFieldHandle f_down, f_trigger, f_release, f_stick_l, f_stick_r, f_analog_l, f_analog_r;
static PadState pending, last;
static int ready; // 0 not tried, 1 linked, -1 failed
static bool test_mode;
static unsigned updates, taps, seen;

// A method of `type` called `name` whose first parameter's type is `first_param`.
static REFrameworkMethodHandle overload(const char* type, const char* name, const char* first_param) {
    REFrameworkTypeDefinitionHandle t = sdk->tdb->find_type(tdb, type);
    if (!t) return NULL;
    REFrameworkMethodHandle methods[512];
    unsigned count = 0;
    if (sdk->type_definition->get_methods(t, methods, sizeof(methods), &count) != 0) return NULL;
    for (unsigned i = 0; i < count && i < 512; i++) {
        if (strcmp(sdk->method->get_name(methods[i]), name) != 0) continue;
        if (!first_param) return methods[i];
        REFrameworkMethodParameter params[8];
        unsigned n = 0;
        if (sdk->method->get_params(methods[i], params, sizeof(params), &n) != 0 || n == 0) continue;
        char tn[256] = {0};
        unsigned len = 0;
        sdk->type_definition->get_full_name(params[0].t, tn, sizeof(tn), &len);
        if (strcmp(tn, first_param) == 0) return methods[i];
    }
    return NULL;
}

static bool call(REFrameworkMethodHandle m, void* self, void** args, unsigned nargs, InvokeRet* out) {
    if (!m) return false;
    memset(out, 0, sizeof(*out));
    REFrameworkResult r = sdk->method->invoke(m, self, args, nargs * sizeof(void*), out, sizeof(*out));
    return r == 0 && !out->exception_thrown;
}

static REFrameworkFieldHandle field(const char* name) {
    REFrameworkFieldHandle f = sdk->tdb->find_field(tdb, "app.hid.Device", name);
    if (!f) say("missing field app.hid.Device.%s", name);
    return f;
}

// Create the dummy pad, link it to the player and make it the active pad.
static void link_pad(void) {
    ready = -1;
    void* ds = sdk->functions->get_managed_singleton("app.hid.DeviceSystem");
    REFrameworkTypeDefinitionHandle dummy_t = sdk->tdb->find_type(tdb, "via.hid.DummyDualSenseDevice");
    REFrameworkManagedObjectHandle dummy = dummy_t ? sdk->type_definition->create_instance(dummy_t, 0) : NULL;
    if (!ds || !dummy) { say("vpad: DeviceSystem=%p dummy=%p", ds, (void*)dummy); return; }
    InvokeRet out;
    void* link_args[2] = { (void*)(uintptr_t)PLAYER_USER, dummy };
    bool linked = call(overload("app.hid.DeviceSystem", "linkDevice", "System.UInt32"), ds, link_args, 2, &out);
    void* get_args[1] = { (void*)(uintptr_t)PLAYER_USER };
    bool got = call(overload("app.hid.DeviceSystem", "getDevice", "System.UInt32"), ds, get_args, 1, &out);
    device = got ? *(REFrameworkManagedObjectHandle*)out.bytes : NULL;
    void* active_args[1] = { device };
    bool active = device && call(overload("app.hid.DeviceSystem", "set_activePadDevice", NULL), ds, active_args, 1, &out);
    say("vpad: linkDevice=%d getDevice=%p set_activePadDevice=%d", linked, (void*)device, active);
    f_down = field("<GamePadButtonDown>k__BackingField");
    f_trigger = field("<GamePadButtonTrigger>k__BackingField");
    f_release = field("<GamePadButtonRelease>k__BackingField");
    f_stick_l = field("<StickLeft>k__BackingField");
    f_stick_r = field("<StickRight>k__BackingField");
    f_analog_l = field("<AnalogLeft>k__BackingField");
    f_analog_r = field("<AnalogRight>k__BackingField");
    m_is_down = overload("app.PlayerCommandUpdater", "isDown", NULL);
    if (device && f_down && f_trigger && f_release) ready = 1;
}

static void put_u32(REFrameworkFieldHandle f, uint32_t v) {
    if (f) *(uint32_t*)sdk->field->get_data_raw(f, device, false) = v;
}

static void put_vec2(REFrameworkFieldHandle f, float x, float y) {
    if (!f) return;
    float* p = (float*)sdk->field->get_data_raw(f, device, false);
    p[0] = x;
    p[1] = y;
}

static void put_f32(REFrameworkFieldHandle f, float v) {
    if (f) *(float*)sdk->field->get_data_raw(f, device, false) = v;
}

static void write_state(const PadState* s) {
    put_u32(f_down, s->buttons);
    put_u32(f_trigger, s->buttons & ~last.buttons);
    put_u32(f_release, last.buttons & ~s->buttons);
    put_vec2(f_stick_l, s->lx, s->ly);
    put_vec2(f_stick_r, s->rx, s->ry);
    put_f32(f_analog_l, s->lt);
    put_f32(f_analog_r, s->rt);
    last = *s;
}

// Test mode: tap A, and ask the game whether Jump is down while we do.
static void test_tick(void* updater) {
    PadState s = {0};
    bool down = (updates % 120) < 10;
    if (down) s.buttons = BUTTON_A;
    write_state(&s);
    if (!down || !m_is_down) return;
    taps++;
    InvokeRet out;
    void* args[1] = { (void*)(uintptr_t)JUMP_HASH };
    if (call(m_is_down, updater, args, 1, &out) && out.bytes[0]) seen++;
    if (taps % 50 == 0) say("vpad test: tap frames=%u  isDown(Jump)=%u", taps, seen);
}

static int on_command_update(int argc, void** argv, REFrameworkTypeDefinitionHandle* tys, unsigned long long ret) {
    (void)tys; (void)ret;
    updates++;
    if (ready == 0 && updates > 300) link_pad();
    if (ready != 1) return REFRAMEWORK_HOOK_CALL_ORIGINAL;
    if (test_mode) test_tick(argc > 1 ? argv[1] : NULL);
    else write_state(&pending);
    return REFRAMEWORK_HOOK_CALL_ORIGINAL;
}

bool vpad_init(const REFrameworkPluginInitializeParam* param, SayFn log_fn) {
    sdk = param->sdk;
    say = log_fn;
    tdb = sdk->functions->get_tdb();
    REFrameworkMethodHandle update = overload("app.PlayerCommandUpdater", "update", NULL);
    if (!update) { say("vpad: PlayerCommandUpdater.update not found"); return false; }
    sdk->functions->add_hook(update, on_command_update, NULL, false);
    say("vpad: hooked PlayerCommandUpdater.update");
    return true;
}

void vpad_set(const PadState* state) { pending = *state; }

void vpad_enable_test(void) { test_mode = true; say("vpad: TEST MODE (tap A, count isDown(Jump))"); }
