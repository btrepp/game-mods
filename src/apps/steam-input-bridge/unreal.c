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

// UInputComponent: TArray<FInputAxisBinding> AxisBindings (0x38 bytes each: FName at +4,
// TSharedPtr<delegate> at +0x10) and TArray<TSharedPtr<FInputActionBinding>> ActionBindings
// (binding: EInputEvent at +2, FName at +4, TSharedPtr<delegate> at +0x10). The arrays sit
// at +0xC0 / +0x100 in UE 5.5 (MW5 Clans) and +0xD0 / +0x110 in UE 4.26 (MW5 Mercenaries):
// picked per component by which one holds known input names.
// Delegate (TDelegate): instance pointer at +0; instance: FWeakObjectPtr object index and
// member function pointer at +0x18 / +0x20 (both versions). UObject::InternalIndex at +0xC.
// Bindings made in Blueprints (dynamic delegates, at +0x30) aren't followed.
enum {
    AXIS_SIZE = 0x38, BIND_EVENT = 2, BIND_NAME = 4, BIND_DELEGATE = 0x10, INST_WEAK = 0x18, INST_FN = 0x20, OBJ_INDEX = 0xC,
};
static const uintptr_t AXIS_ARRAYS[] = { 0xC0, 0xD0 }, ACTION_ARRAYS[] = { 0x100, 0x110 };

static uintptr_t comps[32], objs[48];
static uintptr_t axis_at[32], action_at[32]; // per component, 0 = none found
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

static void detect_layouts(void);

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
    detect_layouts();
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
    if (!rd(shared, &inst, 8) || !rd(inst + INST_WEAK, &weak, 4) || !rd(inst + INST_FN, &fn, 8)) return false;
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

static int name_known(int idx) {
    for (int k = 0; k < name_count; k++) if (names[k].index == idx) return 1;
    return 0;
}

// The candidate offset whose array holds the most known names (0 if none does).
static uintptr_t pick(uintptr_t comp, const uintptr_t* cands, bool ptrs) {
    uintptr_t best = 0;
    int best_hits = 0;
    for (int c = 0; c < 2; c++) {
        uintptr_t data;
        int num, hits = 0;
        if (!array(comp + cands[c], &data, &num)) continue;
        for (int i = 0; i < num && i < 64; i++) {
            uintptr_t e = ptrs ? 0 : data + (uintptr_t)i * AXIS_SIZE;
            int idx;
            if (ptrs && !rd(data + (uintptr_t)i * 16, &e, 8)) continue;
            if (rd(e + BIND_NAME, &idx, 4) && idx > 0 && name_known(idx)) hits++;
        }
        if (hits > best_hits) { best_hits = hits; best = cands[c]; }
    }
    return best;
}

static void detect_layouts(void) {
    for (int c = 0; c < comp_count; c++) {
        axis_at[c] = pick(comps[c], AXIS_ARRAYS, false);
        action_at[c] = pick(comps[c], ACTION_ARRAYS, true);
    }
}

bool ue_axis(const char* name, UHandler* out) {
    int want = name_index(name);
    if (want < 0) return false;
    for (int c = 0; c < comp_count; c++) {
        uintptr_t data;
        int num;
        if (!axis_at[c] || !array(comps[c] + axis_at[c], &data, &num)) continue;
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
        if (!action_at[c] || !array(comps[c] + action_at[c], &data, &num)) continue;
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
static bool known_name(int idx) {
    for (int k = 0; k < name_count; k++) if (names[k].index == idx) return true;
    return false;
}

// For a new engine version: find the binding tables in each component by looking for
// arrays whose entries carry known input names. Reports array offset, element stride, the
// name's offset in the element, and whether elements are pointers (TSharedPtr arrays).
static void scan_layouts(void) {
    for (int c = 0; c < comp_count; c++) {
        for (uintptr_t off = 0x40; off <= 0x300; off += 8) {
            uintptr_t data;
            int num;
            if (!array(comps[c] + off, &data, &num) || num < 3 || !readable(data, 8)) continue;
            for (int ptrs = 1; ptrs >= 0; ptrs--) {
                for (uintptr_t stride = ptrs ? 8 : 0x10; stride <= (ptrs ? 16 : 0x100); stride += 8) {
                    if (!readable(data, (size_t)num * stride)) continue;
                    for (uintptr_t k = 0; k <= 0x20; k += 4) {
                        int hits = 0;
                        for (int i = 0; i < num; i++) {
                            uintptr_t e = data + (uintptr_t)i * stride;
                            int idx;
                            if (ptrs && !rd(e, &e, 8)) continue;
                            if (rd(e + k, &idx, 4) && idx > 0 && known_name(idx)) hits++;
                        }
                        if (hits * 10 >= num * 6)
                            say("scan comp %d +0x%llx: %s stride 0x%llx name +0x%llx: %d/%d", c, (unsigned long long)off,
                                ptrs ? "ptr array" : "inline", (unsigned long long)stride, (unsigned long long)k, hits, num);
                    }
                }
            }
        }
    }
}

// Every action binding of every listed component: name, event, bound object index, and
// whether it resolves (native handler on a listed object).
static void dump_bindings(void) {
    scan_layouts();
    for (int c = 0; c < comp_count; c++) {
        uintptr_t data;
        int num;
        if (!action_at[c] || !array(comps[c] + action_at[c], &data, &num)) { say("comp %d %llx: no action bindings found", c, (unsigned long long)comps[c]); continue; }
        say("comp %d %llx: %d action bindings at +0x%llx, axes at +0x%llx", c, (unsigned long long)comps[c], num,
            (unsigned long long)action_at[c], (unsigned long long)axis_at[c]);
        for (int i = 0; i < num; i++) {
            uintptr_t b, shared = 0, inst = 0, fn = 0;
            int idx = -1, weak = -1;
            unsigned char ev = 0;
            if (!rd(data + (uintptr_t)i * 16, &b, 8) || !rd(b + BIND_NAME, &idx, 4)) continue;
            rd(b + BIND_EVENT, &ev, 1);
            rd(b + BIND_DELEGATE, &shared, 8);
            if (shared && rd(shared, &inst, 8) && inst) { rd(inst + INST_WEAK, &weak, 4); rd(inst + INST_FN, &fn, 8); }
            const char* nm = "?";
            for (int k = 0; k < name_count; k++) if (names[k].index == idx) nm = names[k].name;
            UHandler h;
            say("  %s ev%d shared=%llx inst=%llx weak=%d fn=%llx %s", nm, ev, (unsigned long long)shared,
                (unsigned long long)inst, weak, (unsigned long long)fn, shared && resolve_delegate(shared, &h) ? "ok" : "-");
        }
    }
}
#endif
