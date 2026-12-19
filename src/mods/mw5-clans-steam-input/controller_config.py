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

# One action in several sets (same name, target and title): rebinding it moves it everywhere.
PAUSE = ("Pause", "START", "Pause menu / Start")
BACK = ("Back", "B", "Back / Cancel")
GRID = ("BattleGrid", "BACK", "Battle grid")
WHEEL = ("RadialMenu", "DUP", "Command wheel")

# set -> [(action, target, title)]. A target is an XInput output (what an Xbox pad
# would do), "game:<GameAction>" (the bridge calls that game action's own handlers,
# so it needs no pad button: keyboard-only controls get a Steam action too), or AIM
# (a mouse-like action the bridge feeds to the game's mouse-look axes, bound to gyro).
SETS = {
    "Piloting": [
        ("Throttle", "LS", "Throttle / Turn"),
        ("Torso", "RS", "Torso / Aim"),
        ("Aim", "AIM", "Gyro aim"),
        ("FireGroup2", "LT", "Fire group 2"),
        ("FireGroup1", "RT", "Fire group 1"),
        ("JumpJets", "A", "Jump jets"),
        BACK,
        ("Stop", "X", "Full stop / Interact"),
        ("CenterLegs", "Y", "Center legs"),
        ("FireGroup5", "LB", "Fire group 5"),
        ("WeaponSwap", "RB", "Weapon swap"),
        ("TargetNearest", "L3", "Target nearest"),
        ("CycleZoom", "R3", "Cycle zoom"),
        WHEEL,
        ("ToggleView", "DRIGHT", "Toggle view"),
        ("ScanMode", "DDOWN", "Scan mode"),
        ("EditWeaponGroups", "DLEFT", "Edit weapon groups"),
        PAUSE,
        GRID,
        ("FireGroup3", "game:FireWeaponGroup3", "Fire group 3"),
        ("FireGroup4", "game:FireWeaponGroup4", "Fire group 4"),
        ("CenterTorso", "game:CenterTorso", "Center torso"),
        ("TargetNextHostile", "game:TargetNextHostile", "Next hostile target"),
        # Keyboard-only game controls. The trackpads hold the next most useful ones (see
        # GAME_DEFAULTS); the rest are unbound, for the player to place in Steam.
        ("FireGroup6", "game:FireWeaponGroup6", "Fire group 6"),
        ("TargetPrevHostile", "game:TargetPrevHostile", "Previous hostile target"),
        ("Override", "game:ToggleOverride", "Heat override"),
        ("MASCHold", "game:ActivateMASC", "MASC (hold)"),
        ("NightVision", "game:ToggleNightVision", "Night vision"),
        ("FreeLook", "game:ToggleFreeLook", "Free look (hold)"),
        ("ArmLockHold", "game:TemporaryToggleArmLock", "Arm lock (hold)"),
        ("Power", "game:TogglePower", "Power up / shut down"),
        ("ECM", "game:CycleECMMode", "Cycle ECM mode"),
        ("ArmLock", "game:PermanentToggleArmLock", "Arm lock (toggle)"),
        ("MASC", "game:ToggleMASC", "MASC (toggle)"),
        ("ClearTarget", "game:ClearTarget", "Clear target"),
        ("TargetFriendly", "game:TargetNearestFriendlyToCrosshair", "Target friendly at crosshair"),
        ("ZoomIn", "game:IncreaseZoom", "Zoom in"),
        ("ZoomOut", "game:DecreaseZoom", "Zoom out"),
        ("Objectives", "game:ToggleObjectivePanel", "Objectives panel"),
        ("ThrottleDecay", "game:ToggleThrottleDecay", "Throttle decay on/off"),
        ("FormationSpeed", "game:MoveAtFormationSpeed", "Move at formation speed"),
        ("HUD", "game:ToggleHUD", "Hide / show HUD"),
        ("Throttle10", "game:SetThrottleTo10", "Throttle 10%"),
        ("Throttle20", "game:SetThrottleTo20", "Throttle 20%"),
        ("Throttle30", "game:SetThrottleTo30", "Throttle 30%"),
        ("Throttle40", "game:SetThrottleTo40", "Throttle 40%"),
        ("Throttle50", "game:SetThrottleTo50", "Throttle 50%"),
        ("Throttle60", "game:SetThrottleTo60", "Throttle 60%"),
        ("Throttle70", "game:SetThrottleTo70", "Throttle 70%"),
        ("Throttle80", "game:SetThrottleTo80", "Throttle 80%"),
        ("Throttle90", "game:SetThrottleTo90", "Throttle 90%"),
        ("ThrottleMax", "game:SetThrottleToMax", "Throttle full"),
    ],
    "Radial": [
        ("WheelSelect", "RS", "Wheel: select"),
        ("WheelThrottle", "LS", "Throttle / Turn"),
        ("WheelConfirm", "RT", "Wheel: confirm"),
        BACK,
        WHEEL,
        PAUSE,
    ],
    "Battlegrid": [
        ("GridCamera", "LS", "Move camera"),
        ("GridCursor", "RS", "Move cursor"),
        ("GridZoomOut", "LT", "Zoom out"),
        ("GridZoomIn", "RT", "Zoom in"),
        ("GridSelect", "A", "Select / Attack / Move to"),
        BACK,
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
        PAUSE,
        GRID,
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
# A second input for an action that already has its pad button (source, input).
# The weapon group switch (a hold) on both lower grips: each hand shifts its own trigger
# and bumper with its middle finger. A squeeze mid-burst doesn't change the firing group.
EXTRA = {PREFIX + "WeaponSwap": [("switch", "button_back_right"), ("switch", "button_back_left")]}
# game: actions with a default button (the back grips, which an Xbox pad lacks);
# the rest are left unbound for the player to place in Steam's layout editor.
GAME_DEFAULTS = {PREFIX + n: src for n, src in {
    # Back grips get only controls that are harmless when squeezed by accident in a tense
    # moment: nothing that fires, costs heat, or moves the aim. Fire groups 3-6 come from the game's own banks (RB
    # switches RT 1/3, LT 2/4, LB 5/6; the HUD shows the bank), like its default pad layout.
    # Upper grips: targeting (a stray press only changes the target). Not center torso: by
    # accident it snaps the aim back to the legs.
    "TargetPrevHostile": ("switch", "button_back_left_upper"),
    "TargetNextHostile": ("switch", "button_back_right_upper"),
    # (lower grips: the weapon group switch, see EXTRA. Not free look: held by accident it
    # stops the torso following the aim.)
    # Right trackpad: 4-way click, with the right thumb already resting there for gyro aim.
    "FreeLook": ("right_trackpad", "dpad_north"), "ArmLockHold": ("right_trackpad", "dpad_south"),
    "CenterTorso": ("right_trackpad", "dpad_east"), "ClearTarget": ("right_trackpad", "dpad_west"),
    # Left trackpad touch menu (lifts the driving thumb): occasional controls, top left first.
    **{n: ("left_trackpad", f"touch_menu_button_{i}") for i, n in enumerate([
        "Override", "MASC", "NightVision",
        "ECM", "Power", "Objectives",
        "ThrottleMax", "Throttle50", "ArmLock"])},
}.items()}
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
    out += ["\t}", '\t"localization"', "\t{", '\t\t"english"', "\t\t{"]
    out += [f'\t\t\t"Set_{s}"\t\t"{s}"' for s in SETS]
    out += [f'\t\t\t"Action_{n}"\t\t"{t}"' for n, _, t in unique()]
    out += ["\t\t}", "\t}"]
    return "\n".join(out)


def layout_groups() -> str:
    out, gid = [], 0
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
    return "\n".join(out)


def manifest() -> str:
    cfg = "\n".join(f'\t\t"{c}"\t{{ "0" {{ "path" "{LAYOUT}" }} }}' for c in
                    ["controller_triton", "controller_neptune", "controller_ps5",
                     "controller_xboxone", "controller_xbox360"])
    return ('"In Game Actions"\n{\n\t"major_revision"\t\t"11"\n\t"minor_revision"\t\t"0"\n'
            f'\t"configurations"\n\t{{\n{cfg}\n\t}}\n{actions_block()}\n}}\n')


def layout() -> str:
    return ('"controller_mappings"\n{\n\t"version"\t\t"3"\n\t"revision"\t\t"13"\n'
            '\t"major_revision"\t\t"11"\n\t"minor_revision"\t\t"0"\n'
            '\t"title"\t\t"MechWarrior 5: Clans (game-mods)"\n'
            '\t"description"\t\t"Gamepad controls as game actions, one action set per game mode"\n'
            '\t"controller_type"\t\t"controller_neptune"\n'
            f"{actions_block()}\n{layout_groups()}\n}}\n")


def mapping() -> str:
    out = ["# steam-input-bridge mapping for MechWarrior 5: Clans (generated by controller_config.py)",
           "# Steam action -> XInput output or game action; the first set is the default."]
    out += [f"set {s}" for s in SETS]
    out += [f"state {st} {s}" for st, s in STATES.items()]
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
