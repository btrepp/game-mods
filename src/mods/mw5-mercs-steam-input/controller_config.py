#!/usr/bin/env python3
"""Generate controller_config/ (Steam action manifest, default layout, bridge mapping).

One table below is the source of truth: per action set, each action's XInput
target (what the game sees) and its title (what Steam shows). Run after editing:
    python3 controller_config.py
"""
from pathlib import Path

APPID = 784080
LAYOUT = "mw5mercs_gamepad.vdf"

# Game state (written by the SteamInputState UE4SS script) -> action set.
STATES = {"piloting": "Piloting", "menu": "Menu"}

# One action in several sets (same name, target and title): rebinding it moves it everywhere.
PAUSE = ("Pause", "START", "Pause menu / Start")
BACK = ("Back", "B", "Back / Close command panel")
GRID = ("BattleGrid", "BACK", "Battle grid")

# set -> [(action, target, title)]. A target is an XInput output (what an Xbox pad
# would do), "game:<GameAction>" (the bridge calls that game action's own handlers,
# so it needs no pad button: keyboard-only controls get a Steam action too), or AIM
# (a mouse-like action the bridge feeds to the game's mouse-look axes, bound to gyro).
# Pad buttons follow the game's own gamepad defaults (DefaultInput.ini; FINDINGS.md).
SETS = {
    "Piloting": [
        ("Throttle", "LS", "Throttle / Turn"),
        ("Torso", "RS", "Torso / Aim"),
        ("Aim", "AIM", "Gyro aim"),
        ("FireGroup1", "LT", "Fire group 1"),
        ("FireGroup2", "RT", "Fire group 2"),
        ("FireGroup3", "LB", "Fire group 3"),
        ("FireGroup4", "RB", "Fire group 4"),
        ("Interact", "A", "Full stop / Interact"),
        BACK,
        ("CycleZoom", "X", "Cycle zoom"),
        ("CenterLegs", "Y", "Center legs"),
        ("JumpJets", "L3", "Jump jets"),
        ("TargetNearest", "R3", "Target nearest at crosshair"),
        ("CommandUp", "DUP", "Command panel up"),
        ("CommandRight", "DRIGHT", "Command panel right"),
        ("CommandDown", "DDOWN", "Command panel down"),
        ("CommandLeft", "DLEFT", "Command panel left"),
        PAUSE,
        GRID,
        # Keyboard-only game controls. The grips and trackpads hold the most useful ones
        # (see GAME_DEFAULTS); the rest are unbound, for the player to place in Steam.
        ("FireGroup5", "game:FireWeaponGroup5", "Fire group 5"),
        ("FireGroup6", "game:FireWeaponGroup6", "Fire group 6"),
        ("CenterTorso", "game:CenterTorso", "Center torso"),
        ("TargetNextHostile", "game:TargetNextHostile", "Next hostile target"),
        ("TargetPrevHostile", "game:TargetPrevHostile", "Previous hostile target"),
        ("Override", "game:ToggleOverride", "Heat override"),
        ("MASCHold", "game:ActivateMASC", "MASC (hold)"),
        ("MASC", "game:ToggleMASC", "MASC (toggle)"),
        ("NightVision", "game:ToggleNightVision", "Night vision"),
        ("FreeLook", "game:ToggleFreeLook", "Free look (hold)"),
        ("ArmLockHold", "game:TemporaryToggleArmLock", "Arm lock (hold)"),
        ("ArmLock", "game:PermanentToggleArmLock", "Arm lock (toggle)"),
        ("Power", "game:TogglePower", "Power up / shut down"),
        ("ECM", "game:CycleECMMode", "Cycle ECM mode"),
        ("ClearTarget", "game:ClearTarget", "Clear target"),
        ("TargetFriendly", "game:TargetNearestFriendlyToCrosshair", "Target friendly at crosshair"),
        ("ToggleView", "game:ToggleView", "Toggle view"),
        ("ZoomIn", "game:IncreaseZoom", "Zoom in"),
        ("ZoomOut", "game:DecreaseZoom", "Zoom out"),
        ("Objectives", "game:ToggleObjectivePanel", "Objectives panel"),
        ("ThrottleDecay", "game:ToggleThrottleDecay", "Throttle decay on/off"),
        ("FormationSpeed", "game:MoveAtFormationSpeed", "Move at formation speed"),
        ("ChainFire", "game:ToggleChainFire", "Chain fire on/off"),
        ("NextWeaponGroup", "game:SelectNextWeaponGroup", "Next weapon group"),
        ("PrevWeaponGroup", "game:SelectPreviousWeaponGroup", "Previous weapon group"),
        ("Eject", "game:EjectPilot", "Eject"),
        ("HUD", "game:ToggleHUD", "Hide / show HUD"),
        *[(f"Throttle{n}", f"game:SetThrottleTo{n}", f"Throttle {n}%") for n in range(10, 100, 10)],
        ("ThrottleMax", "game:SetThrottleToMax", "Throttle full"),
    ],
    "Menu": [
        ("Navigate", "LS", "Navigate"),
        ("Scroll", "RS", "Scroll / Rotate"),
        ("MenuLT", "LT", "Left trigger"),
        ("MenuRT", "RT", "Right trigger"),
        ("Confirm", "A", "Confirm / Skip"),
        BACK,
        ("MenuX", "X", "Option X"),
        ("MenuY", "Y", "Option Y"),
        ("TabLeft", "LB", "Previous tab"),
        ("TabRight", "RB", "Next tab"),
        ("MenuL3", "L3", "Left stick click"),
        ("MenuR3", "R3", "Right stick click"),
        ("Up", "DUP", "Up"),
        ("Right", "DRIGHT", "Right"),
        ("Down", "DDOWN", "Down"),
        ("Left", "DLEFT", "Left"),
        PAUSE,
        ("MenuView", "BACK", "View"),
    ],
}

# The game's built-in Unreal SteamController plugin asks Steam for a digital action named
# after each of the game's own input actions and turns presses into that action's gamepad
# key: a Steam action sharing a game name fires twice (once through the bridge), and one
# whose game action has no gamepad key crashes the game. So every Steam action gets a
# prefix no game input name has. See FINDINGS.md.
PREFIX = "SI_"
# Steam's per-game limits (STEAM_INPUT_MAX_DIGITAL_ACTIONS / _ANALOG_ACTIONS in the SDK),
# counted by name: an action in several sets has one handle. Checked below.
MAX_DIGITAL, MAX_ANALOG = 256, 24
SETS = {s: [(PREFIX + n, t, title) for n, t, title in acts] for s, acts in SETS.items()}

STICKS, TRIGGERS = {"LS", "RS"}, {"LT", "RT"}
# XInput target -> (layout group source, input name inside that group)
BUTTONS = {
    "A": ("button_diamond", "button_a"), "B": ("button_diamond", "button_b"),
    "X": ("button_diamond", "button_x"), "Y": ("button_diamond", "button_y"),
    "LB": ("switch", "left_bumper"), "RB": ("switch", "right_bumper"),
    "START": ("switch", "button_escape"), "BACK": ("switch", "button_menu"),
    "L3": ("joystick", "click"), "R3": ("right_joystick", "click"),
    "DUP": ("dpad", "dpad_north"), "DRIGHT": ("dpad", "dpad_east"),
    "DDOWN": ("dpad", "dpad_south"), "DLEFT": ("dpad", "dpad_west"),
}
SOURCES = {"button_diamond": "four_buttons", "switch": "switches", "joystick": "joystick_move",
           "right_joystick": "joystick_move", "dpad": "dpad", "left_trigger": "trigger",
           "right_trigger": "trigger", "left_trackpad": "touch_menu", "right_trackpad": "dpad"}
# Group settings by source: the left pad is a 3x3 touch menu (rest a thumb to see the
# labels, click the one under it).
MENU = 9
# Right trackpad: 4-way ("layout" 0; the default, 1, is 8-way and fires two commands on a
# diagonal). [verified: picking 4-way in Steam's editor saves "layout" "0"]
SETTINGS = {"left_trackpad": {"touch_menu_button_count": str(MENU), "touch_menu_show_labels": "1"},
            "right_trackpad": {"layout": "0", "requires_click": "1"}}
# Gyro aim is on while the right thumb touches the stick (bit 47) or pad (20), and while it
# presses A/B/X/Y (4-7), so jump jets and the other face buttons don't drop the aim.
GYRO_BUTTONS = sum(1 << b for b in (4, 5, 6, 7, 20, 47))
# A second input for an action that already has its button (source, input).
EXTRA: dict[str, list[tuple[str, str]]] = {PREFIX + n: [src] for n, src in {
    # Back grips get only controls that are harmless when squeezed by accident in a tense
    # moment: nothing that fires, costs heat, or moves the aim. (Also on the left pad.)
    "ToggleView": ("switch", "button_back_left"),
    "NightVision": ("switch", "button_back_right"),
}.items()}
# game: actions with a default button (the back grips, which an Xbox pad lacks);
# the rest are left unbound for the player to place in Steam's layout editor.
GAME_DEFAULTS = {PREFIX + n: src for n, src in {
    # Upper back grips (see EXTRA for the lower ones).
    "TargetPrevHostile": ("switch", "button_back_left_upper"),
    "TargetNextHostile": ("switch", "button_back_right_upper"),
    # Right trackpad: 4-way click, with the right thumb already resting there for gyro aim.
    "FreeLook": ("right_trackpad", "dpad_north"), "ArmLockHold": ("right_trackpad", "dpad_south"),
    "CenterTorso": ("right_trackpad", "dpad_east"), "ClearTarget": ("right_trackpad", "dpad_west"),
    # Left trackpad touch menu (lifts the driving thumb): toggles flicked now and then, one
    # row per kind. Nothing that fires or needs timing: fire groups 5-6 and the throttle
    # steps are left for the player to place.
    **{n: ("left_trackpad", f"touch_menu_button_{i}") for i, n in enumerate([
        "NightVision", "ToggleView", "Objectives",   # seeing
        "Override", "MASC", "ECM",                   # mech systems
        "Power", "ArmLock", "ThrottleDecay"])},      # rarely
}.items()}
# VR: Steam's overlay (touch menu labels) is not drawn in the headset, so a layer over
# Piloting, which the bridge activates while UEVR runs in the game ("vr-layer" in
# xinput_bridge.txt), replaces everything that needs the screen with controls found by
# feel. Per source: input -> (tap, hold); each is an action name in Piloting, a
# ("key", KEY, label) keyboard key (for the VR mods' own hotkeys), or None. A hold is
# HOLD_MS (POWER_MS for power, so it isn't toggled by accident) and stops the tap.
VR_LAYER, VR_PARENT = "PilotingVR", "Piloting"
HOLD_MS, POWER_MS = 500, 800
VR = {
    # Left pad: 4-way click, like the right one.
    "left_trackpad": {"dpad_north": ("Objectives", None), "dpad_east": ("MASC", None),
                      "dpad_south": ("ECM", None), "dpad_west": ("ArmLock", None)},
    "switch": {
        "button_menu": ("BattleGrid", ("key", "F9", "Recenter VR")),       # UEVR recenter
        "button_back_left": ("ToggleView", "Power"),
        "button_back_right": ("NightVision", ("key", "F8", "Ares menu")),  # MechWarriorVR
    },
    "dpad": {
        "dpad_north": ("CommandUp", "ThrottleDecay"),
        "dpad_east": ("CommandRight", ("key", "PERIOD", "Next lancemate")),       # MechWarriorVR
        "dpad_south": ("CommandDown", "Override"),
        "dpad_west": ("CommandLeft", ("key", "COMMA", "Previous lancemate")),     # MechWarriorVR
    },
}
VR_SETTINGS = {"left_trackpad": {"layout": "0", "requires_click": "1"}}

# The game's mouse-look axes, and the scale from Steam's mouse delta to their input.
AIM = "game-axes MouseLookHorizontal MouseLookVertical 0.025 -0.025"
ANALOG_SOURCE = {"LS": "joystick", "RS": "right_joystick", "LT": "left_trigger", "RT": "right_trigger"}


def actions_block() -> str:
    out = ['\t"actions"', "\t{"]
    for s, acts in SETS.items():
        out += [f'\t\t"{s}"', "\t\t{", f'\t\t\t"title"\t\t"#Set_{s}"', '\t\t\t"legacy_set"\t\t"0"']
        sticks = [a for a in acts if a[1] in STICKS | {"AIM"}]
        trig = [a for a in acts if a[1] in TRIGGERS]
        btn = [a for a in acts if a[1] not in STICKS | TRIGGERS | {"AIM"}]
        if sticks:
            out += ['\t\t\t"StickPadGyro"', "\t\t\t{"]
            out += [f'\t\t\t\t"{n}"\t{{ "title" "#Action_{n}"\t"input_mode" '
                    f'"{"absolute_mouse" if t == "AIM" else "joystick_move"}" }}' for n, t, _ in sticks]
            out += ["\t\t\t}"]
        if trig:
            out += ['\t\t\t"AnalogTrigger"', "\t\t\t{"] + [f'\t\t\t\t"{n}"\t\t"#Action_{n}"' for n, _, _ in trig] + ["\t\t\t}"]
        out += ['\t\t\t"Button"', "\t\t\t{"] + [f'\t\t\t\t"{n}"\t\t"#Action_{n}"' for n, _, _ in btn] + ["\t\t\t}"]
        out += ["\t\t}"]
    out += ["\t}", '\t"action_layers"', "\t{", f'\t\t"{VR_LAYER}"', "\t\t{",
            f'\t\t\t"title"\t\t"#Layer_{VR_LAYER}"', '\t\t\t"legacy_set"\t\t"1"',
            '\t\t\t"set_layer"\t\t"1"', f'\t\t\t"parent_set_name"\t\t"{VR_PARENT}"', "\t\t}", "\t}"]
    out += ['\t"localization"', "\t{", '\t\t"english"', "\t\t{"]
    out += [f'\t\t\t"Set_{s}"\t\t"{s}"' for s in SETS]
    out += [f'\t\t\t"Layer_{VR_LAYER}"\t\t"Piloting in VR (no touch menus)"']
    out += [f'\t\t\t"Action_{n}"\t\t"{t}"' for n, _, t in unique()]
    out += ["\t\t}", "\t}"]
    return "\n".join(out)


def binding(s: str, x) -> str:
    """A layout binding: an action name in set s, or ("key", KEY, label)."""
    if isinstance(x, tuple):
        return f"key_press {x[1]}, {x[2]}, "
    assert any(n == PREFIX + x for n, _, _ in SETS[s]), f"{x} is not in {s}"
    return f"game_action {s} {PREFIX}{x}, , "


def tap_hold(inp: str, s: str, tap, hold) -> str:
    """An input that does tap when pressed, or (if given) hold when held instead."""
    acts = []
    if tap:
        st = ' "settings" { "interruptable" "1" }' if hold else ""
        acts.append(f'"Full_Press" {{ "bindings" {{ "binding" "{binding(s, tap)}" }}{st} }}')
    if hold:
        ms = POWER_MS if hold == "Power" else HOLD_MS
        acts.append(f'"Long_Press" {{ "bindings" {{ "binding" "{binding(s, hold)}" }} '
                    f'"settings" {{ "long_press_time" "{ms}" }} }}')
    return f'\t\t\t"{inp}" {{ "activators" {{ {" ".join(acts)} }} }}'


def vr_layer(gid: int, preset: int, parent: dict[str, list[str]]) -> list[str]:
    """Groups and preset of the VR layer: its sources replace the parent's."""
    out, bindings = [], []
    for src, inputs in VR.items():
        lines = {} if src == "left_trackpad" else {l.split('"')[1]: l for l in parent.get(src, [])}
        for inp, (tap, hold) in inputs.items():
            lines[inp] = tap_hold(inp, VR_PARENT, tap, hold)
        mode = "dpad" if src in VR_SETTINGS else SOURCES[src]
        out += ['\t"group"', "\t{", f'\t\t"id"\t\t"{gid}"', f'\t\t"mode"\t\t"{mode}"',
                '\t\t"inputs"', "\t\t{"] + list(lines.values()) + ["\t\t}"]
        if src in VR_SETTINGS:
            out += ['\t\t"settings"', "\t\t{"] + [f'\t\t\t"{k}"\t\t"{v}"' for k, v in VR_SETTINGS[src].items()] + ["\t\t}"]
        out += ["\t}"]
        bindings.append(f'\t\t\t"{gid}"\t\t"{src} active"')
        gid += 1
    out += ['\t"preset"', "\t{", f'\t\t"id"\t\t"{preset}"', f'\t\t"name"\t\t"{VR_LAYER}"',
            '\t\t"group_source_bindings"', "\t\t{"] + bindings + ["\t\t}", "\t}"]
    return out


def layout_groups() -> str:
    out, gid = [], 0
    parent_inputs: dict[str, list[str]] = {}
    for preset, (s, acts) in enumerate(SETS.items()):
        groups = {}
        for src in SOURCES:
            groups[src] = {"inputs": [], "analog": None}
        aim = None
        for n, t, _ in acts:
            if t == "AIM":
                aim = n
            elif t in BUTTONS or n in GAME_DEFAULTS:
                src, inp = BUTTONS.get(t) or GAME_DEFAULTS[n]
                groups[src]["inputs"].append(
                    f'\t\t\t"{inp}" {{ "activators" {{ "Full_Press" {{ "bindings" {{ "binding" "game_action {s} {n}, , " }} }} }} }}')
            elif t in ANALOG_SOURCE:
                groups[ANALOG_SOURCE[t]]["analog"] = n
            for src, inp in EXTRA.get(n, []):
                groups[src]["inputs"].append(
                    f'\t\t\t"{inp}" {{ "activators" {{ "Full_Press" {{ "bindings" {{ "binding" "game_action {s} {n}, , " }} }} }} }}')
        if s == VR_PARENT:
            parent_inputs = {src: g["inputs"] for src, g in groups.items()}
        bindings = []
        for src, g in groups.items():
            if not g["inputs"] and not g["analog"]:
                continue
            out += ['\t"group"', "\t{", f'\t\t"id"\t\t"{gid}"', f'\t\t"mode"\t\t"{SOURCES[src]}"',
                    '\t\t"inputs"', "\t\t{"] + g["inputs"] + ["\t\t}"]
            if g["analog"]:
                out += ['\t\t"gameactions"', "\t\t{", f'\t\t\t"{s}"\t\t"{g["analog"]}"', "\t\t}"]
            if src in SETTINGS:
                out += ['\t\t"settings"', "\t\t{"] + [f'\t\t\t"{k}"\t\t"{v}"' for k, v in SETTINGS[src].items()] + ["\t\t}"]
            out += ["\t}"]
            bindings.append(f'\t\t\t"{gid}"\t\t"{src} active"')
            gid += 1
        if aim:  # gyro drives the aim action (Steam's default: while the right thumb rests)
            out += ['\t"group"', "\t{", f'\t\t"id"\t\t"{gid}"', '\t\t"mode"\t\t"gyro_to_mouse"',
                    '\t\t"inputs"', "\t\t{", "\t\t}",
                    '\t\t"settings"', "\t\t{", f'\t\t\t"gyro_ratchet_button_mask"\t\t"{GYRO_BUTTONS}"', "\t\t}",
                    '\t\t"gameactions"', "\t\t{", f'\t\t\t"{s}"\t\t"{aim}"', "\t\t}", "\t}"]
            bindings.append(f'\t\t\t"{gid}"\t\t"gyro active"')
            gid += 1
        out += ['\t"preset"', "\t{", f'\t\t"id"\t\t"{preset}"', f'\t\t"name"\t\t"{s}"',
                '\t\t"group_source_bindings"', "\t\t{"] + bindings + ["\t\t}", "\t}"]
    out += vr_layer(gid, len(SETS), parent_inputs)
    return "\n".join(out)


def manifest() -> str:
    cfg = "\n".join(f'\t\t"{c}"\t{{ "0" {{ "path" "{LAYOUT}" }} }}' for c in
                    ["controller_triton", "controller_neptune", "controller_ps5",
                     "controller_xboxone", "controller_xbox360"])
    return ('"In Game Actions"\n{\n\t"major_revision"\t\t"11"\n\t"minor_revision"\t\t"0"\n'
            f'\t"configurations"\n\t{{\n{cfg}\n\t}}\n{actions_block()}\n}}\n')


def layout() -> str:
    return ('"controller_mappings"\n{\n\t"version"\t\t"3"\n\t"revision"\t\t"14"\n'
            '\t"major_revision"\t\t"11"\n\t"minor_revision"\t\t"0"\n'
            '\t"title"\t\t"MechWarrior 5: Mercenaries (game-mods)"\n'
            '\t"description"\t\t"Gamepad controls as game actions, one action set per game mode"\n'
            '\t"controller_type"\t\t"controller_neptune"\n'
            f"{actions_block()}\n{layout_groups()}\n}}\n")


def mapping() -> str:
    out = ["# steam-input-bridge mapping for MechWarrior 5: Mercenaries (generated by controller_config.py)",
           "# Steam action -> XInput output or game action; the first set is the default."]
    out += [f"set {s}" for s in SETS]
    out += [f"state {st} {s}" for st, s in STATES.items()]
    out += [f"vr-layer {VR_LAYER}"]
    def target(t: str) -> str:
        return AIM if t == "AIM" else f"game {t[5:]}" if t.startswith("game:") else t
    out += [f"{n} {target(t)}" for n, t, _ in unique()]
    return "\n".join(out) + "\n"


def unique() -> list[tuple[str, str, str]]:
    """Every action once, in first-use order; a name shared by sets must mean one thing."""
    seen: dict[str, tuple[str, str, str]] = {}
    for acts in SETS.values():
        for a in acts:
            assert seen.setdefault(a[0], a) == a, f"{a[0]} differs between sets"
    return list(seen.values())


def check_limits() -> None:
    analog = sum(1 for _, t, _ in unique() if t in STICKS | TRIGGERS | {"AIM"})
    digital = len(unique()) - analog
    assert digital <= MAX_DIGITAL, f"{digital} digital actions; Steam allows {MAX_DIGITAL}"
    assert analog <= MAX_ANALOG, f"{analog} analog actions; Steam allows {MAX_ANALOG}"


def main() -> None:
    check_limits()
    d = Path(__file__).resolve().parent / "controller_config"
    (d / f"game_actions_{APPID}.vdf").write_text(manifest())
    (d / LAYOUT).write_text(layout())
    (d / "xinput_bridge.txt").write_text(mapping())


if __name__ == "__main__":
    main()
