"""The action manifest: what the game's actions are, as Steam shows them."""

from .table import unique
from .vdf import write

CONTROLLERS = ("controller_triton", "controller_neptune", "controller_ps5", "controller_xboxone",
               "controller_xbox360")


def version(text):
    major, minor = text.split(".")
    return [("major_revision", str(int(major))), ("minor_revision", str(int(minor)))]


def title(its):
    return f"#Action_{its.name}"


def action_set(name, its):
    out = [("title", f"#Set_{name}"), ("legacy_set", "0")]
    modes = {"stick": "joystick_move", "mouse": "absolute_mouse"}
    if moves := [(a.name, [("title", title(a)), ("input_mode", modes[a.kind])]) for a in its if a.kind in modes]:
        out.append(("StickPadGyro", moves))
    if triggers := [(a.name, title(a)) for a in its if a.kind == "trigger"]:
        out.append(("AnalogTrigger", triggers))
    return [*out, ("Button", [(a.name, title(a)) for a in its if a.kind == "button"])]


def actions(table):
    """The layout has these as well."""
    out = [("actions", [(name, action_set(name, its)) for name, its in table.sets.items()])]
    words = [(f"Set_{name}", name) for name in table.sets]
    if vr := table.vr:
        out.append(("action_layers", [(vr.name, [("title", f"#Layer_{vr.name}"), ("legacy_set", "1"),
                                                 ("set_layer", "1"), ("parent_set_name", vr.over)])]))
        words.append((f"Layer_{vr.name}", vr.title))
    words += [(f"Action_{its.name}", its.title) for its in unique(table.sets)]
    return [*out, ("localization", [("english", words)])]


def manifest(table):
    layouts = [(controller, [("0", [("path", table.layout)])]) for controller in CONTROLLERS]
    return write("In Game Actions", [*version(table.manifest_version), ("configurations", layouts), *actions(table)])
