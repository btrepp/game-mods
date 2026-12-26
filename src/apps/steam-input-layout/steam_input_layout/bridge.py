"""What steam-input-bridge does with each action."""

from .table import unique


def bridge(table):
    lines = [f"# steam-input-bridge's mapping for {table.name}, made from steam-input.toml",
             "# Steam action -> XInput output or game action. The first set is the default."]
    lines += [f"set {name}" for name in table.sets]
    lines += [f"state {state} {name}" for state, name in table.states.items()]
    if table.vr:
        lines.append(f"vr-layer {table.vr.name}")
    lines += [f"{its.name} {its.target}" for its in unique(table.sets)]
    return "\n".join(lines) + "\n"
