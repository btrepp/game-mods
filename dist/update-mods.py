"""Points mods at the newest version of the downloads they get from others.

    python3 dist/update-mods.py list         # which have a newer one
    python3 dist/update-mods.py update MOD   # change its files, and print a commit message
    python3 dist/update-mods.py released RELEASES FILES   # point ours at what was just released, and commit that

From others, only versions that have been out for a week, and for places that say what's newest: GitHub's releases, and BepInEx's own builds. Others are by hand.
"""

import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tomllib
import urllib.parse
import urllib.request
import zipfile
from datetime import datetime, timedelta, timezone
from email.utils import parsedate_to_datetime
from pathlib import Path

SETTLES = timedelta(days=7)
ROOT = Path(__file__).resolve().parent.parent
OURS = "https://github.com/btrepp/game-mods/releases/download/"
GITHUB = re.compile(r"https://github\.com/([^/]+/[^/]+)/releases/download/([^/]+)/([^/]+)")
BEPINEX = re.compile(r"(https://builds\.bepinex\.dev)(/projects/[^/]+)/(\d+)/([^/]+)")


def request(url, method="GET"):
    headers = {"User-Agent": "game-mods"}
    token = os.environ.get("GH_TOKEN")
    if token and url.startswith("https://api.github.com/"):
        headers["Authorization"] = f"Bearer {token}"
    return urllib.request.urlopen(urllib.request.Request(url, headers=headers, method=method), timeout=120)


def get(url):
    with request(url) as reply:
        return reply.read()


def number(text):
    """What people call a version: 01470 in nightly-01470-dc8a6f9, 4.0.0 in v4.0.0."""
    return re.search(r"\d+(\.\d+)*", text)[0]


def is_settled(date):
    """Whether it's been out for a while, as the worst ones are gone or fixed by then."""
    return datetime.now(timezone.utc) - date >= SETTLES


def published(release):
    return datetime.fromisoformat(release["published_at"])


def newest_on_github(repo, tag, file):
    """The newest release with the same file. Its name can have the version in it."""
    api = f"https://api.github.com/repos/{repo}/releases"
    ours = published(json.loads(get(f"{api}/tags/{tag}")))
    releases = [r for r in json.loads(get(f"{api}?per_page=100")) if not r["draft"] and not r["prerelease"]]
    for release in sorted(releases, key=published, reverse=True):
        if published(release) <= ours:
            return None
        name = file.replace(number(tag), number(release["tag_name"]))
        for asset in release["assets"]:
            if asset["name"] == name and is_settled(published(release)):
                return asset["browser_download_url"], number(release["tag_name"])
    return None


def newest_bepinex(site, project, ours, file):
    """The one on the project's page with the same name, up to the version."""
    kind = file[: file.index(f"-6.0.0-be.{ours}")]
    page = get(site + project).decode()
    links = re.findall(rf'"({re.escape(project)}/(\d+)/{re.escape(kind)}-\d[^"]*)"', page)
    for link, build in sorted(links, key=lambda found: int(found[1]), reverse=True):
        if int(build) <= int(ours):
            return None
        url = site + urllib.parse.quote(link, safe="/%")
        with request(url, method="HEAD") as reply:
            if is_settled(parsedate_to_datetime(reply.headers["Last-Modified"])):
                return url, build
    return None


def newest(url):
    """Its link and version, or None if it's the one we have, or there's no telling."""
    if found := GITHUB.fullmatch(url):
        return newest_on_github(*found.groups())
    if found := BEPINEX.fullmatch(url):
        return newest_bepinex(*found.groups())
    return None


def version(url):
    found = GITHUB.fullmatch(url) or BEPINEX.fullmatch(url)
    return number(found[2]) if found.re is GITHUB else found[3]


def tomls():
    return sorted(ROOT.glob("*/mods/*/modset.toml"))


def mods():
    return {f.parent.name: tomllib.loads(f.read_text()) for f in tomls()}


def platforms(mod):
    """Those that get their files from someone else's link."""
    links = [(p, p.get("source", {}).get("url", "")) for p in mod.get("platform", {}).values()]
    return [p for p, url in links if url and not url.startswith(OURS)]


def checked(archive, files):
    """Stops if what the mod takes out of it isn't there any more."""
    names = zipfile.ZipFile(io.BytesIO(archive)).namelist()
    for file in files:
        if file != "." and not any(name == file or name.startswith(f"{file}/") for name in names):
            raise ValueError(f"the new one has no {file}, so this needs a person")
    return hashlib.sha256(archive).hexdigest()


def replace_all(old, new):
    """Everywhere, as a mod can be built against the same download that another gives to players."""
    for file in ROOT.glob("*/mods/**/*"):
        if file.suffix in (".toml", ".nix") and old in (text := file.read_text()):
            file.write_text(text.replace(old, new))


def users(name, all_mods):
    """The mods that bring it in, however far down, by game."""
    def requires(mod):
        wanted = [r if isinstance(r, str) else r["mod"] for r in mod.get("requires", {}).values()]
        return {re.split(r"[#/]", address)[-1] for address in wanted}

    found, todo = {}, [name]
    while todo:
        for other, mod in all_mods.items():
            if other not in found and todo[0] in requires(mod):
                found[other] = mod.get("game")
                todo.append(other)
        todo.pop(0)
    games = {}
    for mod, address in found.items():
        if address:
            games.setdefault(address.split("/")[-1], []).append(mod)
    return games


def game_name(folder):
    game = tomllib.loads((ROOT / "src/games" / folder / "game.toml").read_text())
    return game["description"]


def update(name):
    all_mods = mods()
    old = new = None
    for platform in platforms(all_mods[name]):
        source = platform["source"]
        if not (found := newest(source["url"])):
            continue
        url, new = found
        old = version(source["url"])
        sha256 = checked(get(url), platform["files"])
        replace_all(source["url"], url)
        replace_all(source["sha256"], sha256)
    if not new:
        sys.exit(f"nothing newer for {name}")
    file = next(file for file in tomls() if file.parent.name == name)
    first, rest = file.read_text().split("\n", 1)
    file.write_text(re.sub(rf"\b{re.escape(old)}\b", new, first) + "\n" + rest)
    print(f"chore({name}): {old} to {new}\n")
    print(f"{url}\n\nNobody has tried games with it yet. If one breaks, a set can have an older one with at. Used by:\n")
    for game, users_of in sorted(users(name, all_mods).items()):
        print(f"- {game_name(game)} ({', '.join(sorted(users_of))})")


def ours_now(file, tag, archive):
    """What its modset.toml says once it's at that release."""
    text = file.read_text()
    mod = tomllib.loads(text)
    named = [name for platform in mod.get("platform", {}).values() for name in platform.get("files", {})]
    sha256 = checked(archive.read_bytes(), named + [mod["tool"]] if "tool" in mod else named)
    now = f'source.url = "{OURS}{tag}/{archive.name}"\nsource.sha256 = "{sha256}"'
    return re.sub(rf'source\.url = "{re.escape(OURS)}[^"]*"\nsource\.sha256 = "[^"]*"', now, text)


def use_released(releases, files):
    """`releases` has lines of `file tag`. One that its modset.toml doesn't fit stays at the last that did."""
    tags = dict(line.split() for line in releases.read_text().splitlines())
    changed, bad = [], []
    for file in tomls():
        name = file.parent.name
        if not (tag := tags.get(f"{name}.zip")):
            continue
        try:
            now = ours_now(file, tag, files / f"{name}.zip")
        except ValueError as error:
            bad.append(f"{name}: {error}")
            continue
        if now != file.read_text():
            file.write_text(now)
            changed.append(file)
    if changed:
        names = ", ".join(file.parent.name for file in changed)
        git = ["git", "-C", str(ROOT), "commit", "-m", f"chore: use the new build of {names}", "--", *map(str, changed)]
        subprocess.run(git, check=True)
    if bad:
        sys.exit("\n".join(bad))


def main():
    match sys.argv[1:]:
        case ["list"]:
            for name, mod in mods().items():
                if any(newest(platform["source"]["url"]) for platform in platforms(mod)):
                    print(name)
        case ["update", name]:
            try:
                update(name)
            except ValueError as error:
                sys.exit(f"{name}: {error}")
        case ["released", releases, files]:
            use_released(Path(releases), Path(files))
        case _:
            sys.exit(__doc__)


main()
