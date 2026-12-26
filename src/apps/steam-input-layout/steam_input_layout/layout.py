"""The default layout: which input does which action, in each set."""

from .inputs import GYRO_BUTTONS, MODES, SOURCES, settings
from .manifest import actions, version
from .vdf import write


class Group:
    """An input source, like the D-pad, in one set."""

    def __init__(self, mode):
        self.mode, self.inputs, self.analog = mode, {}, None


def activators(presses):
    """More than one for the same input is a press, and holding it instead."""
    out = []
    for press in presses:
        binding = ("bindings", [("binding", press.binding)])
        if press.after is not None:
            out.append(("Long_Press", [binding, ("settings", [("long_press_time", str(press.after))])]))
        elif len(presses) > 1:
            out.append(("Full_Press", [binding, ("settings", [("interruptable", "1")])]))
        else:
            out.append(("Full_Press", [binding]))
    return [("activators", out)]


def put(groups, its, bindings, name):
    group = groups.setdefault(its.source, Group(its.mode))
    if group.mode != its.mode:
        raise ValueError(f"{name} has {its.source} as both a menu and 4-way")
    group.inputs[its.name] = bindings


def simple(name, its):
    return [("activators", [("Full_Press", [("bindings", [("binding", f"game_action {name} {its.name}, , ")])])])]


def groups_of(name, its):
    groups = {}
    for action in its:
        for on in action.on:
            if on.name in groups.get(on.source, Group(on.mode)).inputs:
                raise ValueError(f"{name} has two actions on {on.name}")
            put(groups, on, simple(name, action), name)
        if action.analog:
            groups.setdefault(action.analog, Group(MODES[action.analog])).analog = action.name
    return {source: groups[source] for source in SOURCES if source in groups}


def layered(layer, parent):
    """A layer replaces whole sources, so it repeats what stays the same."""
    groups = {}
    for on, presses in layer.inputs:
        before = parent.get(on.source)
        if on.source not in groups and before and before.mode == on.mode:
            groups[on.source] = Group(on.mode)
            groups[on.source].inputs = dict(before.inputs)
        put(groups, on, activators(presses), layer.name)
    return groups


def gyro(name, table):
    """The set's aim if it has one, or else Steam's own mouse."""
    aim = [its.name for its in table.sets[name] if its.kind == "mouse"]
    if aim:
        return [("settings", [("gyro_ratchet_button_mask", str(GYRO_BUTTONS))]), ("gameactions", [(name, aim[0])])]
    return [] if name in table.gyro_mouse else None


def written(name, groups, gyro_has):
    """What each source has."""
    out = []
    for source, group in groups.items():
        has = [("mode", group.mode), ("inputs", list(group.inputs.items()))]
        if group.analog:
            has.append(("gameactions", [(name, group.analog)]))
        if its := settings(source, group.mode):
            has.append(("settings", list(its.items())))
        out.append((source, has))
    if gyro_has is not None:
        out.append(("gyro", [("mode", "gyro_to_mouse"), ("inputs", []), *gyro_has]))
    return out


def presets(table):
    sets = {name: groups_of(name, its) for name, its in table.sets.items()}
    out = [(name, written(name, groups, gyro(name, table))) for name, groups in sets.items()]
    if table.vr:
        out.append((table.vr.name, written(table.vr.name, layered(table.vr, sets[table.vr.over]), None)))
    return out


def layout(table):
    content = [("version", "3"), ("revision", str(table.revision)), *version(table.layout_version),
               ("title", f"{table.name} (game-mods)"), ("description", table.description),
               ("controller_type", "controller_neptune"), *actions(table)]
    group = 0
    for preset, (name, sources) in enumerate(presets(table)):
        bindings = []
        for source, has in sources:
            content.append(("group", [("id", str(group)), *has]))
            bindings.append((str(group), f"{source} active"))
            group += 1
        content.append(("preset", [("id", str(preset)), ("name", name), ("group_source_bindings", bindings)]))
    return write("controller_mappings", content)
