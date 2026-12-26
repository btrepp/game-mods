"""Reads a game's steam-input.toml, and says what's wrong with it."""

import re
from typing import NamedTuple

from .inputs import BUTTONS, INPUTS, STICKS, TRIGGERS

# Steam's own, by name: an action in several sets counts once.
MAX_DIGITAL, MAX_ANALOG = 256, 24


class Action(NamedTuple):
    name: str
    title: str
    kind: str  # button, stick, trigger or mouse
    target: str  # what the bridge does with it
    analog: str | None  # the layout's source, if it's a stick or trigger
    on: tuple  # inputs


class Press(NamedTuple):
    binding: str
    after: int | None = None  # milliseconds, if it's held


class Layer(NamedTuple):
    name: str
    title: str
    over: str
    inputs: list  # (input, [Press])


class Table(NamedTuple):
    app: int
    name: str
    description: str
    layout: str
    manifest_version: str
    layout_version: str
    revision: int
    gyro_mouse: list
    states: dict
    sets: dict
    vr: Layer | None


def take(what, of, required, optional=()):
    if missing := [key for key in required if key not in of]:
        raise ValueError(f"{what} needs {', '.join(missing)}")
    if unknown := of.keys() - {*required, *optional}:
        raise ValueError(f"{what} can't have {', '.join(sorted(unknown))}")


def word(text):
    if not re.fullmatch(r"\w+", text, re.ASCII):
        raise ValueError(f"{text!r} can only have letters, digits and _")
    return text


def known(what, name, names):
    if name not in names:
        raise ValueError(f"{what}: {name!r} isn't one of {', '.join(names)}")
    return name


def action(name, says, prefix):
    kinds = [kind for kind in ("pad", "game", "mouse") if kind in says]
    if len(kinds) != 1:
        raise ValueError(f"{name} needs one of pad, game or mouse")
    take(name, says, ("title", *kinds), ("scale",) if kinds == ["mouse"] else ("on",))
    on = [INPUTS[known(name, i, INPUTS)] for i in says.get("on", [])]
    kind, target, analog = "button", says.get("pad"), None
    if kinds == ["game"]:
        target = f"game {word(says['game'])}"
    elif kinds == ["mouse"]:
        (x, y), (sx, sy) = says["mouse"], says["scale"]
        kind, target = "mouse", f"game-axes {word(x)} {word(y)} {sx} {sy}"
    elif target in STICKS | TRIGGERS:
        kind, analog = "stick" if target in STICKS else "trigger", (STICKS | TRIGGERS)[target]
        if on:
            raise ValueError(f"{name} isn't a button, so it can't be on others")
    else:
        on.insert(0, BUTTONS[known(name, target, (*BUTTONS, *STICKS, *TRIGGERS))])
    return Action(prefix + word(name), says["title"], kind, target, analog, tuple(on))


def unique(sets):
    """Every action once. In two sets it has to be the same, as Steam only knows it by name."""
    seen = {}
    for its in (its for actions in sets.values() for its in actions):
        if seen.setdefault(its.name, its) != its:
            raise ValueError(f"{its.name} differs between sets")
    return list(seen.values())


def press(says, after, layer, sets, prefix):
    """The name of an action, or a key of the keyboard."""
    if isinstance(says, dict):
        take("a key", says, ("key", "title"))
        return Press(f"key_press {word(says['key'])}, {says['title']}, ", after)
    known(layer, prefix + says, [its.name for its in sets])
    return Press(f"game_action {layer} {prefix}{says}, , ", after)


def read_layer(says, sets, prefix):
    take("vr", says, ("layer", "title", "over", "inputs"))
    over = known("vr.over", says["over"], sets)
    inputs = []
    for name, its in says["inputs"].items():
        take(name, its, (), ("press", "hold", "hold-ms"))
        presses = [press(its["press"], None, over, sets[over], prefix)] if "press" in its else []
        if "hold" in its:
            presses.append(press(its["hold"], its.get("hold-ms", 500), over, sets[over], prefix))
        inputs.append((INPUTS[known("vr.inputs", name, INPUTS)], presses))
    return Layer(word(says["layer"]), says["title"], over, inputs)


def read(says):
    take("it", says, ("app", "name", "description", "layout", "version", "revision", "sets"),
         ("layout-version", "prefix", "gyro-mouse", "states", "vr"))
    prefix = says.get("prefix", "")
    sets = {word(s): [action(n, its, prefix) for n, its in actions.items()] for s, actions in says["sets"].items()}
    analog = sum(its.kind != "button" for its in unique(sets))
    if analog > MAX_ANALOG or len(unique(sets)) - analog > MAX_DIGITAL:
        raise ValueError(f"Steam allows {MAX_DIGITAL} buttons, and {MAX_ANALOG} sticks, triggers and mice")
    states = {word(state): known(state, s, sets) for state, s in says.get("states", {}).items()}
    return Table(says["app"], says["name"], says["description"], says["layout"], says["version"],
                 says.get("layout-version", says["version"]), says["revision"],
                 [known("gyro-mouse", s, sets) for s in says.get("gyro-mouse", [])], states, sets,
                 read_layer(says["vr"], sets, prefix) if "vr" in says else None)
