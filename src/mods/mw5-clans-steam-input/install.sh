#!/usr/bin/env bash
# Install native Steam Input for MechWarrior 5: Clans on Linux / SteamOS (Proton).
#   ./install.sh             install the bridge DLL + controller_config, set the xinput1_4 override
#   ./install.sh --uninstall remove them again
#   ./install.sh --force     install even if the game build is outside mod.json's tested range
# Run with the game closed.
APPID=2000890
GAMEDIR="MechWarrior 5 Clans"
EXEDIR="MW5Clans/Binaries/Win64"
PROCESS='MechWarrior-Win64-Shipping[.]exe'
set -euo pipefail
cd "$(dirname "$0")"

# Compare the installed game build with the range in mod.json. Exit 0 = tested, 2 = untested.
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

pgrep -f "$PROCESS" >/dev/null && { echo "Quit the game first." >&2; exit 1; }

# Find the game and its Proton prefix in any Steam library.
GAME="" PFX="" LIB=""
while read -r lib; do
    [[ -z $GAME && -d "$lib/steamapps/common/$GAMEDIR" ]] && GAME="$lib/steamapps/common/$GAMEDIR" && LIB=$lib
    [[ -z $PFX && -d "$lib/steamapps/compatdata/$APPID/pfx" ]] && PFX="$lib/steamapps/compatdata/$APPID/pfx"
done < <(sed -n 's/^\s*"path"\s*"\(.*\)"/\1/p' "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf")
[[ -n $GAME ]] || { echo "$GAMEDIR not found in any Steam library." >&2; exit 1; }
[[ -n $PFX ]] || { echo "No Proton prefix yet - launch the game once, then rerun." >&2; exit 1; }
REG="$PFX/user.reg"
DLL="${GAME:?}/${EXEDIR:?}/xinput1_4.dll"
CC="${GAME:?}/controller_config"

if [[ ${1:-} == --uninstall ]]; then
    rm -f "${DLL:?}" "${GAME:?}/${EXEDIR:?}/steam_input_bridge.log"
    [[ -d $CC ]] && chmod -R u+w "$CC"
    rm -rf "${CC:?}"
    sed -i '/^"xinput1_4"="native,builtin"\r\?$/d' "$REG"
    echo "Removed."
    exit 0
fi

[[ -f xinput1_4.dll ]] || { echo "xinput1_4.dll missing: use a release zip or 'nix build .#<mod>'." >&2; exit 1; }

# The bridge replaces the game's XInput DLL; a patch can change how the game loads it.
if ! build_check "$LIB"; then
    [[ ${1:-} == --force ]] || { echo "Refusing: rerun with --force to try anyway." >&2; exit 1; }
    echo "--force: installing on an untested build." >&2
fi
if [[ -e $DLL ]] && ! grep -q steam-input-bridge "$DLL"; then
    echo "$DLL exists and isn't ours; not overwriting." >&2
    exit 1
fi

install -m644 xinput1_4.dll "$DLL"
[[ -d $CC ]] && chmod -R u+w "$CC"
rm -rf "${CC:?}"
cp -r --no-preserve=mode controller_config "$CC"

# Load xinput1_4.dll from the game folder without a launch option.
if ! grep -q '^"xinput1_4"=' "$REG"; then
    cp "$REG" "$REG.bak-game-mods"
    python3 - "$REG" <<'PY'
import sys
p = sys.argv[1]
lines = open(p, newline='').read().split('\n')
i = next(n for n, l in enumerate(lines) if l.startswith('[Software\\\\Wine\\\\DllOverrides]'))
j = i + 1
while j < len(lines) and lines[j].startswith('#'):
    j += 1
lines.insert(j, '"xinput1_4"="native,builtin"')
open(p, 'w', newline='').write('\n'.join(lines))
PY
fi

echo "Installed into $GAME"
echo "Steam Input will now show this game's own actions and the mod's default layout."
