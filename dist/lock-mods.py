"""Writes the modset.lock of mods here, and commits them.

    python3 dist/lock-mods.py            # all that need one
    python3 dist/lock-mods.py MOD...     # only these

Like `modset lock`, but with what's committed here instead of what's on GitHub. One mod's lock has the commit of
another, so this way a change that goes through several is a single push. Don't rebase or squash these commits, as the locks have their hashes.
"""

import hashlib
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "btrepp/game-mods"
GIT = f"git+https://github.com/{REPO}#"
HEADER = "# Written by modset. Run `modset lock` on this folder to pick the newest releases.\n\n"
# In git's order, which is what the checksum goes by.
FILES = ("game.toml", "modset.lock", "modset.toml")


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], check=True, capture_output=True, text=True).stdout.strip()


def folders():
    """Of every mod and game, by its path."""
    files = [*ROOT.glob("src/mods/*/modset.toml"), *ROOT.glob("src/games/*/game.toml")]
    return {f.parent.relative_to(ROOT).as_posix(): f.parent for f in files}


def needs(folder):
    """The addresses of its game and what it requires."""
    found = []
    for name in ("modset.toml", "game.toml"):
        if (file := folder / name).exists():
            text = tomllib.loads(file.read_text())
            found += [r if isinstance(r, str) else r["mod"] for r in text.get("requires", {}).values()]
            if isinstance(text.get("game"), str):
                found.append(text["game"])
    return found


def folder_of(address):
    if address.startswith(GIT):
        return ROOT / address.removeprefix(GIT)
    sys.exit(f"{address} isn't here, so use `modset lock`")


def committed(address):
    """As it is now, and its lock."""
    folder = folder_of(address)
    path = folder.relative_to(ROOT).as_posix()
    if git("status", "--porcelain", "--", path):
        sys.exit(f"commit {path} first")
    commit, seconds = git("log", "-1", "--format=%H %ct", "--", path).split()
    date = datetime.fromtimestamp(int(seconds), timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    entry = {"name": address, "date": date, "commit": commit, "url": f"https://github.com/{REPO}"}
    files = [folder / name for name in FILES if (folder / name).exists()]
    entry["sha256"] = hashlib.sha256(b"".join(file.read_bytes() for file in files)).hexdigest()
    return entry, lock_in(folder)


def lock_in(folder):
    file = folder / "modset.lock"
    return tomllib.loads(file.read_text())["package"] if file.exists() else []


def lock(folder):
    """The newest of what it lists, and what those were made with. The newer one if they differ."""
    direct = {address: committed(address) for address in needs(folder)}
    inner = {entry["name"] for _, its in direct.values() for entry in its}
    found = {}
    for address, (_, its) in direct.items():
        for entry in its if address not in inner else []:
            other = found.get(entry["name"], entry)
            found[entry["name"]] = max(entry, other, key=lambda e: (e.get("date", ""), e["sha256"]))
    found |= {address: entry for address, (entry, _) in direct.items()}
    return [found[name] for name in sorted(found)]


def is_same(old, new):
    """Another commit alone isn't another version."""
    if (old["name"], old["sha256"]) != (new["name"], new["sha256"]):
        return False
    path = old["name"].removeprefix(GIT)
    return git("rev-parse", f"{old['commit']}:{path}") == git("rev-parse", f"{new['commit']}:{path}")


def write(folder):
    """Whether that changed anything."""
    before = {entry["name"]: entry for entry in lock_in(folder)}
    after = [before[e["name"]] if e["name"] in before and is_same(before[e["name"]], e) else e for e in lock(folder)]
    if after == list(before.values()):
        return False
    keys = ("name", "date", "commit", "url", "sha256")
    entries = ["".join(f'{key} = "{e[key]}"\n' for key in keys if key in e) for e in after]
    (folder / "modset.lock").write_text(HEADER + "\n".join(f"[[package]]\n{entry}" for entry in entries))
    return True


def depth(folder):
    return max((1 + depth(folder_of(address)) for address in needs(folder)), default=0)


def main():
    names = sys.argv[1:]
    if any(name.startswith("-") for name in names):
        sys.exit(__doc__)
    chosen = [f for f in folders().values() if needs(f) and (not names or f.name in names)]
    if unknown := set(names) - {f.name for f in chosen}:
        sys.exit(f"nothing to lock for {', '.join(sorted(unknown))}")
    for level in sorted({depth(f) for f in chosen}):
        changed = [f for f in chosen if depth(f) == level and write(f)]
        if changed:
            paths = [str(f / "modset.lock") for f in changed]
            git("add", "--", *paths)
            names = ", ".join(sorted(f.name for f in changed))
            git("commit", "--quiet", "-m", f"chore: lock versions for {names}", "--", *paths)
            print(git("log", "-1", "--format=%h %s"))


main()
