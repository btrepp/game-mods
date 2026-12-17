// Virtual pad for PRAGMATA: an engine dummy DualSense linked to the player, whose
// cached pad state is written right before the game evaluates its commands.
#pragma once
#include <stdbool.h>
#include <stdint.h>
#include "../../../apps/re-engine/API.h"

// Pad state in the game's own terms: via.hid.GamePadButton bits, sticks -1..1,
// triggers 0..1.
typedef struct { uint32_t buttons; float lx, ly, rx, ry, lt, rt; } PadState;

typedef void (*SayFn)(const char* fmt, ...);

// Hook the command updater; the pad is created on the first gameplay update.
bool vpad_init(const REFrameworkPluginInitializeParam* param, SayFn say);

// The state to write on the next command update.
void vpad_set(const PadState* state);

// Test pattern (tap A every 120 updates) instead of vpad_set, with isDown(Jump)
// counted and logged: the go/no-go check for the injection.
void vpad_enable_test(void);
