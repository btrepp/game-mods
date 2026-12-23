#!/usr/bin/env bash
# Install the random song button into STAGE TOUR's native Linux build (see README.md).
#   ./install.sh [--force]           BepInEx, then the plugin once RandomSong.dll is built
#   ./install.sh --uninstall [--all] remove the plugin (--all: BepInEx too)
set -euo pipefail
cd "$(dirname "$0")"

APPID=4452700
URL="https://builds.bepinex.dev/projects/bepinex_be/793/BepInEx-Unity.IL2CPP-linux-x64-6.0.0-be.793%2Bdbc82f0.zip"
SHA=0fce7375836e5383b7927807679fdbefc7bf88ed2073ef83a0f8d086cadbafed

FORCE="" REMOVE="" ALL=""
for arg in "$@"; do
    case $arg in
    --force) FORCE=1 ;;
    --uninstall) REMOVE=1 ;;
    --all) ALL=1 ;;
    *) echo "unknown option: $arg" >&2; exit 1 ;;
    esac
done

build_check() {
    python3 - "$1" <<'PY'
import json, re, sys
mod = json.load(open("mod.json"))
acf = open(f"{sys.argv[1]}/steamapps/appmanifest_{mod['steam_appid']}.acf").read()
build = int(re.search(r'"buildid"\s*"(\d+)"', acf).group(1))
lo, hi = mod["builds"]["min"], mod["builds"]["max"]
if lo <= build <= hi:
    sys.exit(0)
print(f"{mod['game']} is build {build}; this mod was tested on {lo}-{hi}.", file=sys.stderr)
sys.exit(2)
PY
}

LIB=""
while read -r lib; do
    [[ -f "$lib/steamapps/appmanifest_$APPID.acf" ]] && LIB=$lib && break
done < <(sed -n 's/^\s*"path"\s*"\(.*\)"/\1/p' "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf")
[[ -n $LIB ]] || { echo "STAGE TOUR isn't installed." >&2; exit 1; }
GAME="$LIB/steamapps/common/STAGE TOUR"
[[ -f "$GAME/GameAssembly.so" ]] || { echo "Not the native Linux build: $GAME" >&2; exit 1; }
if pgrep -f 'STAGE TOUR/StageTour$' > /dev/null; then echo "Quit STAGE TOUR first." >&2; exit 1; fi

if [[ -n $REMOVE ]]; then
    rm -rf "$GAME/BepInEx/plugins/stage-tour-random-song"
    rm -f "$GAME/BepInEx/config/stage-tour-random-song.cfg"
    if [[ -n $ALL ]]; then
        rm -rf "$GAME/BepInEx" "$GAME/dotnet"
        rm -f "$GAME"/{run_bepinex.sh,libdoorstop.so,.doorstop_version,changelog.txt}
        echo "Removed the mod and BepInEx. Clear the game's launch option in Steam."
    else
        echo "Removed the mod. BepInEx is still there."
    fi
    exit 0
fi

build_check "$LIB" || [[ -n $FORCE ]] || { echo "Use --force to install anyway." >&2; exit 1; }

if [[ ! -d "$GAME/BepInEx" ]]; then
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    curl -fL --progress-bar -o "$tmp/bepinex.zip" "$URL"
    echo "$SHA  $tmp/bepinex.zip" | sha256sum -c --quiet
    unzip -qn "$tmp/bepinex.zip" -d "$GAME"
    chmod +x "$GAME/run_bepinex.sh"
fi

# Unity log forwarding crashes this game's Linux build (FINDINGS.md).
CFG="$GAME/BepInEx/config/BepInEx.cfg"
mkdir -p "${CFG%/*}"
if grep -qs '^UnityLogListening' "$CFG"; then
    sed -i 's/^UnityLogListening.*/UnityLogListening = false/' "$CFG"
else
    printf '[Logging]\n\nUnityLogListening = false\n' >> "$CFG"
fi

if [[ -f RandomSong.dll ]]; then
    install -Dm644 RandomSong.dll "$GAME/BepInEx/plugins/stage-tour-random-song/RandomSong.dll"
    echo "Installed. Press Select in the song list."
else
    echo "BepInEx is in place; now build RandomSong.dll (README.md, steps 2-4) and rerun."
fi
echo "Steam launch option: ./run_bepinex.sh %command%"
