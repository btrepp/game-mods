// Calling an Unreal game's own input handlers by binding name ("game" targets).
//
// A game-side script (UE4SS) writes steam_input_bind.txt: the input components to search,
// the objects handlers may be bound to, and the FName index of every input name. This
// file walks Unreal's binding tables (UE 5.5 layouts, below) to find the native function
// and object each named action/axis is bound to, and calls it like the engine would.
// Everything read is checked first: a stale or wrong pointer means "not bound", not a crash.
#include "unreal.h"

#include <stdio.h>
#include <string.h>
#include <windows.h>

// UE 5.5 UInputComponent: TArray<FInputAxisBinding> AxisBindings at +0xC0 (0x38 bytes each:
// FName at +4, TSharedPtr<delegate> at +0x10) and TArray<TSharedPtr<FInputActionBinding>>
// at +0x100 (binding: EInputEvent at +2, FName at +4, TSharedPtr<delegate> at +0x10).
// Delegate (TDelegate): instance pointer at +0; instance: FWeakObjectPtr object index at
// +0x18, member function pointer at +0x20. UObject::InternalIndex at +0xC.
enum {
    AXIS_ARRAY = 0xC0, AXIS_SIZE = 0x38, ACTION_ARRAY = 0x100,
    BIND_EVENT = 2, BIND_NAME = 4, BIND_DELEGATE = 0x10,
    INST_WEAK_INDEX = 0x18, INST_FUNCTION = 0x20, OBJ_INDEX = 0xC,
};

static uintptr_t comps[32], objs[48];
static int comp_count, obj_count;
static struct { int index; char name[64]; } names[512];
static int name_count;
static int generation;
static uintptr_t image_lo, image_hi;

static bool readable(uintptr_t p, size_t n) {
    MEMORY_BASIC_INFORMATION m;
    if (p < 0x10000 || !VirtualQuery((void*)p, &m, sizeof(m)) || m.State != MEM_COMMIT) return false;
    if (m.Protect & (PAGE_NOACCESS | PAGE_GUARD)) return false;
    return p + n <= (uintptr_t)m.BaseAddress + m.RegionSize;
}

static bool rd(uintptr_t p, void* out, size_t n) {
    if (!readable(p, n)) return false;
    memcpy(out, (void*)p, n);
    return true;
}

static void find_image(void) {
    uintptr_t base = (uintptr_t)GetModuleHandleA(NULL);
    IMAGE_DOS_HEADER* dos = (IMAGE_DOS_HEADER*)base;
    IMAGE_NT_HEADERS* nt = (IMAGE_NT_HEADERS*)(base + dos->e_lfanew);
    image_lo = base;
    image_hi = base + nt->OptionalHeader.SizeOfImage;
}

int ue_generation(void) { return generation; }

#ifdef BRIDGE_DEV
static void dump_bindings(void);
#endif

bool ue_load(const char* path) {
    static FILETIME last;
    WIN32_FILE_ATTRIBUTE_DATA a;
    if (!GetFileAttributesExA(path, GetFileExInfoStandard, &a)) {
        if (comp_count) { comp_count = obj_count = 0; generation++; }
        return false;
    }
    if (CompareFileTime(&a.ftLastWriteTime, &last) == 0) return false;
    FILE* f = fopen(path, "r");
    if (!f) return false;
    last = a.ftLastWriteTime;
    if (!image_lo) find_image();
    comp_count = obj_count = name_count = 0;
    char kind[8], text[64];
    unsigned long long v;
    while (fscanf(f, "%7s", kind) == 1) {
        if (strcmp(kind, "comp") == 0 && fscanf(f, "%llx", &v) == 1) { if (comp_count < 32) comps[comp_count++] = (uintptr_t)v; }
        else if (strcmp(kind, "obj") == 0 && fscanf(f, "%llx", &v) == 1) { if (obj_count < 48) objs[obj_count++] = (uintptr_t)v; }
        else if (strcmp(kind, "name") == 0 && fscanf(f, "%llu %63s", &v, text) == 2) {
            if (name_count < 512) { names[name_count].index = (int)v; snprintf(names[name_count++].name, 64, "%s", text); }
        } else break;
    }
    fclose(f);
    generation++;
#ifdef BRIDGE_DEV
    dump_bindings();
#endif
    return true;
}

static int name_index(const char* name) {
    for (int i = 0; i < name_count; i++) if (strcmp(names[i].name, name) == 0) return names[i].index;
    return -1;
}

// TSharedPtr<TDelegate> object -> handler, if the bound object is one we were told about.
static bool resolve_delegate(uintptr_t shared, UHandler* out) {
    uintptr_t inst, fn;
    int weak;
    if (!rd(shared, &inst, 8) || !rd(inst + INST_WEAK_INDEX, &weak, 4) || !rd(inst + INST_FUNCTION, &fn, 8)) return false;
    if (fn < image_lo || fn >= image_hi) return false;
    for (int i = 0; i < obj_count; i++) {
        int idx;
        if (rd(objs[i] + OBJ_INDEX, &idx, 4) && idx == weak) {
            out->fn = fn; out->obj = objs[i]; out->index = weak;
            return true;
        }
    }
    return false;
}

static bool array(uintptr_t at, uintptr_t* data, int* num) {
    struct { uintptr_t data; int num, max; } a;
    if (!rd(at, &a, sizeof(a)) || a.num < 0 || a.num > 4096 || a.num > a.max) return false;
    *data = a.data; *num = a.num;
    return true;
}

bool ue_axis(const char* name, UHandler* out) {
    int want = name_index(name);
    if (want < 0) return false;
    for (int c = 0; c < comp_count; c++) {
        uintptr_t data;
        int num;
        if (!array(comps[c] + AXIS_ARRAY, &data, &num)) continue;
        for (int i = 0; i < num; i++) {
            uintptr_t e = data + (uintptr_t)i * AXIS_SIZE, shared;
            int idx;
            if (rd(e + BIND_NAME, &idx, 4) && idx == want && rd(e + BIND_DELEGATE, &shared, 8) && resolve_delegate(shared, out)) return true;
        }
    }
    return false;
}

bool ue_action(const char* name, int event, UHandler* out) {
    int want = name_index(name);
    if (want < 0) return false;
    for (int c = 0; c < comp_count; c++) {
        uintptr_t data;
        int num;
        if (!array(comps[c] + ACTION_ARRAY, &data, &num)) continue;
        for (int i = 0; i < num; i++) {
            uintptr_t b, shared;
            int idx;
            unsigned char ev;
            if (!rd(data + (uintptr_t)i * 16, &b, 8) || !rd(b + BIND_NAME, &idx, 4) || idx != want) continue;
            if (!rd(b + BIND_EVENT, &ev, 1) || ev != event) continue;
            if (rd(b + BIND_DELEGATE, &shared, 8) && resolve_delegate(shared, out)) return true;
        }
    }
    return false;
}

// The object must still be the one the handler was resolved for.
static bool alive(const UHandler* h) {
    int idx;
    return h->fn && rd(h->obj + OBJ_INDEX, &idx, 4) && idx == h->index;
}

bool ue_call(const UHandler* h) {
    if (!alive(h)) return false;
    ((void (*)(void*))h->fn)((void*)h->obj);
    return true;
}

bool ue_call_axis(const UHandler* h, float value) {
    if (!alive(h)) return false;
    ((void (*)(void*, float))h->fn)((void*)h->obj, value);
    return true;
}

#ifdef BRIDGE_DEV
#include <stdio.h>
void say(const char* fmt, ...);
// Every action binding of every listed component: name, event, bound object index, and
// whether it resolves (native handler on a listed object).
static void dump_bindings(void) {
    for (int c = 0; c < comp_count; c++) {
        uintptr_t data;
        int num;
        if (!array(comps[c] + ACTION_ARRAY, &data, &num)) { say("comp %d %llx: unreadable", c, (unsigned long long)comps[c]); continue; }
        say("comp %d %llx: %d action bindings", c, (unsigned long long)comps[c], num);
        for (int i = 0; i < num; i++) {
            uintptr_t b, shared = 0, inst = 0, fn = 0;
            int idx = -1, weak = -1;
            unsigned char ev = 0;
            if (!rd(data + (uintptr_t)i * 16, &b, 8) || !rd(b + BIND_NAME, &idx, 4)) continue;
            rd(b + BIND_EVENT, &ev, 1);
            rd(b + BIND_DELEGATE, &shared, 8);
            if (shared && rd(shared, &inst, 8) && inst) { rd(inst + INST_WEAK_INDEX, &weak, 4); rd(inst + INST_FUNCTION, &fn, 8); }
            const char* nm = "?";
            for (int k = 0; k < name_count; k++) if (names[k].index == idx) nm = names[k].name;
            UHandler h;
            say("  %s ev%d shared=%llx inst=%llx weak=%d fn=%llx %s", nm, ev, (unsigned long long)shared,
                (unsigned long long)inst, weak, (unsigned long long)fn, shared && resolve_delegate(shared, &h) ? "ok" : "-");
        }
    }
}
#endif
