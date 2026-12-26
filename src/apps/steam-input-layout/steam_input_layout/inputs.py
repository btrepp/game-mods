"""The inputs of a controller: what a table calls them, and where they are in Steam's layouts."""

from typing import NamedTuple


class Input(NamedTuple):
    source: str
    mode: str
    name: str


STICKS = {"LS": "joystick", "RS": "right_joystick"}
TRIGGERS = {"LT": "left_trigger", "RT": "right_trigger"}

# In the order that layouts have them.
SOURCES = ("button_diamond", "switch", "joystick", "right_joystick", "dpad", "left_trigger", "right_trigger",
           "left_trackpad", "right_trackpad")
MODES = {"button_diamond": "four_buttons", "switch": "switches", "joystick": "joystick_move",
         "right_joystick": "joystick_move", "dpad": "dpad", "left_trigger": "trigger", "right_trigger": "trigger"}

# What an Xbox pad has.
BUTTONS = {name: Input(source, MODES[source], its) for name, source, its in (
    ("A", "button_diamond", "button_a"), ("B", "button_diamond", "button_b"),
    ("X", "button_diamond", "button_x"), ("Y", "button_diamond", "button_y"),
    ("LB", "switch", "left_bumper"), ("RB", "switch", "right_bumper"),
    ("START", "switch", "button_escape"), ("BACK", "switch", "button_menu"),
    ("L3", "joystick", "click"), ("R3", "right_joystick", "click"),
    ("DUP", "dpad", "dpad_north"), ("DRIGHT", "dpad", "dpad_east"),
    ("DDOWN", "dpad", "dpad_south"), ("DLEFT", "dpad", "dpad_west"),
)}

GRIPS = {f"{grip}-grip{upper}": Input("switch", "switches", f"button_back_{grip}{upper.replace('-', '_')}")
         for grip in ("left", "right") for upper in ("", "-upper")}

# A trackpad is either a 4-way click, or a menu of 3x3 that shows on the screen.
MENU = 9
PADS = {f"{side}-pad-{way}": Input(f"{side}_trackpad", "dpad", f"dpad_{its}") for side in ("left", "right")
        for way, its in (("up", "north"), ("right", "east"), ("down", "south"), ("left", "west"))}
MENUS = {f"{side}-pad-{i + 1}": Input(f"{side}_trackpad", "touch_menu", f"touch_menu_button_{i}")
         for side in ("left", "right") for i in range(MENU)}

INPUTS = BUTTONS | GRIPS | PADS | MENUS

PAD_SETTINGS = {
    "touch_menu": {"touch_menu_button_count": str(MENU), "touch_menu_show_labels": "1"},
    # "layout" 1, the default, is 8-way, which clicks two at once on a diagonal.
    "dpad": {"layout": "0", "requires_click": "1"},
}


def settings(source, mode):
    return PAD_SETTINGS[mode] if source.endswith("trackpad") else {}


# While the right thumb is on the stick (bit 47) or trackpad (20), or presses A, B, X or Y (4-7), so that those
# don't drop the aim.
GYRO_BUTTONS = sum(1 << bit for bit in (4, 5, 6, 7, 20, 47))
