// Calling an Unreal game's own input handlers by binding name (see unreal.c).
#pragma once
#include <stdbool.h>
#include <stdint.h>

typedef struct { uintptr_t fn, obj; int index; } UHandler;

bool ue_load(const char* bind_file); // re-read if changed; true when it was
int ue_generation(void);             // bumps on every (re)load: re-resolve handlers
bool ue_action(const char* name, int event, UHandler* out); // event: 0 pressed, 1 released
bool ue_axis(const char* name, UHandler* out);
bool ue_call(const UHandler* h);
bool ue_call_axis(const UHandler* h, float value);
