#!/usr/bin/env python3
"""Generate controller_config/ (Steam action manifest, default layout, bridge mapping).

One table below is the source of truth: per action set, each action's XInput
target (what the game sees) and its title (what Steam shows). Run after editing:
    python3 controller_config.py
"""
from pathlib import Path

APPID = 2000890
LAYOUT = "mw5_gamepad.vdf"

# Game state (written by the ScreenWatch UE4SS mod) -> action set.
STATES = {"piloting": "Piloting", "menu": "Menu", "cinematic": "Menu",
          "battlegrid": "Battlegrid", "radial": "Radial"}

# set -> [(action, XInput target, title)]
SETS = {
    "Piloting": [
        ("Throttle", "LS", "Throttle / Turn"),
        ("Torso", "RS", "Torso / Aim"),
        ("FireGroup2", "LT", "Fire group 2"),
        ("FireGroup1", "RT", "Fire group 1"),
        ("JumpJets", "A", "Jump jets"),
        ("Cancel", "B", "Cancel"),
        ("Stop", "X", "Full stop / Interact"),
        ("CenterLegs", "Y", "Center legs"),
        ("FireGroup5", "LB", "Fire group 5"),
        ("WeaponSwap", "RB", "Weapon swap"),
        ("TargetNearest", "L3", "Target nearest"),
        ("CycleZoom", "R3", "Cycle zoom"),
        ("RadialMenu", "DUP", "Command wheel"),
        ("ToggleView", "DRIGHT", "Toggle view"),
        ("ScanMode", "DDOWN", "Scan mode"),
        ("EditWeaponGroups", "DLEFT", "Edit weapon groups"),
        ("Menu", "START", "Pause menu"),
        ("BattleGrid", "BACK", "Battle grid"),
    ],
    "Radial": [
        ("WheelSelect", "RS", "Wheel: select"),
        ("WheelThrottle", "LS", "Throttle / Turn"),
        ("WheelConfirm", "RT", "Wheel: confirm"),
        ("WheelBack", "B", "Wheel: back"),
        ("WheelClose", "DUP", "Wheel: close"),
        ("WheelMenu", "START", "Pause menu"),
    ],
    "Battlegrid": [
        ("GridCamera", "LS", "Move camera"),
        ("GridCursor", "RS", "Move cursor"),
        ("GridZoomOut", "LT", "Zoom out"),
        ("GridZoomIn", "RT", "Zoom in"),
        ("GridSelect", "A", "Select / Attack / Move to"),
        ("GridClose", "B", "Close"),
        ("GridX", "X", "X button"),
        ("GridLegend", "Y", "Toggle legend"),
        ("GridAirstrike", "LB", "Air strike"),
        ("GridPause", "RB", "Toggle pause"),
        ("GridHoldFire", "L3", "Hold fire"),
        ("GridFormOnMe", "R3", "Form on me"),
        ("GridLance1", "DUP", "Lance slot 1"),
        ("GridLance2", "DRIGHT", "Lance slot 2"),
        ("GridLance3", "DDOWN", "Lance slot 3"),
        ("GridLance4", "DLEFT", "Lance slot 4"),
        ("GridMenu", "START", "Pause menu"),
        ("GridExit", "BACK", "Back to cockpit"),
    ],
    "Menu": [
        ("Navigate", "LS", "Navigate"),
        ("Scroll", "RS", "Scroll / Rotate"),
        ("MenuLT", "LT", "Left trigger"),
        ("MenuRT", "RT", "Right trigger"),
        ("Confirm", "A", "Confirm / Skip"),
        ("Back", "B", "Back"),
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
        ("MenuStart", "START", "Start"),
        ("MenuView", "BACK", "View"),
    ],
}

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
           "right_trigger": "trigger"}
ANALOG_SOURCE = {"LS": "joystick", "RS": "right_joystick", "LT": "left_trigger", "RT": "right_trigger"}


def actions_block() -> str:
    out = ['\t"actions"', "\t{"]
    for s, acts in SETS.items():
        out += [f'\t\t"{s}"', "\t\t{", f'\t\t\t"title"\t\t"#Set_{s}"', '\t\t\t"legacy_set"\t\t"0"']
        sticks = [a for a in acts if a[1] in STICKS]
        trig = [a for a in acts if a[1] in TRIGGERS]
        btn = [a for a in acts if a[1] not in STICKS | TRIGGERS]
        if sticks:
            out += ['\t\t\t"StickPadGyro"', "\t\t\t{"]
            out += [f'\t\t\t\t"{n}"\t{{ "title" "#Action_{n}"\t"input_mode" "joystick_move" }}' for n, _, _ in sticks]
            out += ["\t\t\t}"]
        if trig:
            out += ['\t\t\t"AnalogTrigger"', "\t\t\t{"] + [f'\t\t\t\t"{n}"\t\t"#Action_{n}"' for n, _, _ in trig] + ["\t\t\t}"]
        out += ['\t\t\t"Button"', "\t\t\t{"] + [f'\t\t\t\t"{n}"\t\t"#Action_{n}"' for n, _, _ in btn] + ["\t\t\t}"]
        out += ["\t\t}"]
    out += ["\t}", '\t"localization"', "\t{", '\t\t"english"', "\t\t{"]
    out += [f'\t\t\t"Set_{s}"\t\t"{s}"' for s in SETS]
    out += [f'\t\t\t"Action_{n}"\t\t"{t}"' for acts in SETS.values() for n, _, t in acts]
    out += ["\t\t}", "\t}"]
    return "\n".join(out)


def layout_groups() -> str:
    out, gid = [], 0
    for preset, (s, acts) in enumerate(SETS.items()):
        groups = {}
        for src in SOURCES:
            groups[src] = {"inputs": [], "analog": None}
        for n, t, _ in acts:
            if t in BUTTONS:
                src, inp = BUTTONS[t]
                groups[src]["inputs"].append(
                    f'\t\t\t"{inp}" {{ "activators" {{ "Full_Press" {{ "bindings" {{ "binding" "game_action {s} {n}, , " }} }} }} }}')
            else:
                groups[ANALOG_SOURCE[t]]["analog"] = n
        bindings = []
        for src, g in groups.items():
            if not g["inputs"] and not g["analog"]:
                continue
            out += ['\t"group"', "\t{", f'\t\t"id"\t\t"{gid}"', f'\t\t"mode"\t\t"{SOURCES[src]}"',
                    '\t\t"inputs"', "\t\t{"] + g["inputs"] + ["\t\t}"]
            if g["analog"]:
                out += ['\t\t"gameactions"', "\t\t{", f'\t\t\t"{s}"\t\t"{g["analog"]}"', "\t\t}"]
            out += ["\t}"]
            bindings.append(f'\t\t\t"{gid}"\t\t"{src} active"')
            gid += 1
        if s == "Piloting":  # as before: gyro present but off until the player binds it
            out += ['\t"group"', "\t{", f'\t\t"id"\t\t"{gid}"', '\t\t"mode"\t\t"gyro_to_mouse"',
                    '\t\t"inputs"', "\t\t{", "\t\t}", "\t}"]
            bindings.append(f'\t\t\t"{gid}"\t\t"gyro active"')
            gid += 1
        out += ['\t"preset"', "\t{", f'\t\t"id"\t\t"{preset}"', f'\t\t"name"\t\t"{s}"',
                '\t\t"group_source_bindings"', "\t\t{"] + bindings + ["\t\t}", "\t}"]
    return "\n".join(out)


def manifest() -> str:
    cfg = "\n".join(f'\t\t"{c}"\t{{ "0" {{ "path" "{LAYOUT}" }} }}' for c in
                    ["controller_triton", "controller_neptune", "controller_ps5",
                     "controller_xboxone", "controller_xbox360"])
    return ('"In Game Actions"\n{\n\t"major_revision"\t\t"0"\n\t"minor_revision"\t\t"2"\n'
            f'\t"configurations"\n\t{{\n{cfg}\n\t}}\n{actions_block()}\n}}\n')


def layout() -> str:
    return ('"controller_mappings"\n{\n\t"version"\t\t"3"\n\t"revision"\t\t"2"\n'
            '\t"major_revision"\t\t"0"\n\t"minor_revision"\t\t"2"\n'
            '\t"title"\t\t"MechWarrior 5: Clans (game-mods)"\n'
            '\t"description"\t\t"Gamepad controls as game actions, one action set per game mode"\n'
            '\t"controller_type"\t\t"controller_neptune"\n'
            f"{actions_block()}\n{layout_groups()}\n}}\n")


def mapping() -> str:
    out = ["# steam-input-bridge mapping for MechWarrior 5: Clans (generated by controller_config.py)",
           "# Steam action -> XInput output; the first set is the default."]
    out += [f"set {s}" for s in SETS]
    out += [f"state {st} {s}" for st, s in STATES.items()]
    out += [f"{n} {t}" for acts in SETS.values() for n, t, _ in acts]
    return "\n".join(out) + "\n"


def main() -> None:
    d = Path(__file__).resolve().parent / "controller_config"
    (d / f"game_actions_{APPID}.vdf").write_text(manifest())
    (d / LAYOUT).write_text(layout())
    (d / "xinput_bridge.txt").write_text(mapping())


if __name__ == "__main__":
    main()
