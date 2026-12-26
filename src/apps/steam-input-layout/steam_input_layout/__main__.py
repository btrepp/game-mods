"""Makes a game's controller_config from its steam-input.toml.

    python3 -m steam_input_layout steam-input.toml controller_config
"""

import sys
import tomllib
from pathlib import Path

from .bridge import bridge
from .layout import layout
from .manifest import manifest
from .table import read


def files(says):
    table = read(says)
    return {f"game_actions_{table.app}.vdf": manifest(table), table.layout: layout(table),
            "xinput_bridge.txt": bridge(table)}


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source, folder = map(Path, sys.argv[1:])
    try:
        made = files(tomllib.loads(source.read_text()))
    except ValueError as error:
        sys.exit(f"{source}: {error}")
    folder.mkdir(parents=True, exist_ok=True)
    for name, text in made.items():
        (folder / name).write_text(text)


if __name__ == "__main__":
    main()
