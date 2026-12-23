#!/usr/bin/env bash
# Install the PRAGMATA gamepad+gyro fix on Linux / SteamOS (Proton).
#   ./install.sh             install REFramework + the script, set the dinput8 override
#   ./install.sh --uninstall remove them again
#   ./install.sh --force     install even if the game build isn't the tested one
# Run with the game closed. On Windows: copy dinput8.dll and reframework/ into the
# game folder by hand; no override is needed there.
set -euo pipefail
cd "$(dirname "$0")"

APPID=3357650
REF_TAG=nightly-01470-dc8a6f97ff939b69c6605fb3d76cbfeb9b72d0fd
REF_SHA=cf93daa78a48a03f2a2e88d33be1b665104983e692559b90b28dee65b31953bc
REF_ZIP=vendor/REFramework-${REF_TAG:8:5}.zip

# Is this the game build in modset.toml? 0 = yes, 2 = no.
build_check() {
    local tested build
    tested=$(sed -n 's/^target = .*tested-build = \([0-9]*\).*/\1/p' modset.toml)
    build=$(sed -n 's/.*"buildid"\s*"\([0-9]*\)".*/\1/p' "$1/steamapps/appmanifest_$APPID.acf")
    [[ -n $build && $build == "$tested" ]] && return 0
    echo "The game is build ${build:-unknown}; this mod was tested on $tested." >&2
    return 2
}

pgrep -x PRAGMATA.exe >/dev/null && { echo "Quit PRAGMATA first." >&2; exit 1; }

# Find the game and its Proton prefix in any Steam library.
GAME="" PFX="" LIB=""
while read -r lib; do
    [[ -z $GAME && -d "$lib/steamapps/common/PRAGMATA" ]] && GAME="$lib/steamapps/common/PRAGMATA" && LIB=$lib
    [[ -z $PFX && -d "$lib/steamapps/compatdata/$APPID/pfx" ]] && PFX="$lib/steamapps/compatdata/$APPID/pfx"
done < <(sed -n 's/^\s*"path"\s*"\(.*\)"/\1/p' "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf")
[[ -n $GAME ]] || { echo "PRAGMATA not found in any Steam library." >&2; exit 1; }
[[ -n $PFX ]] || { echo "No Proton prefix yet - launch PRAGMATA once, then rerun." >&2; exit 1; }
REG="$PFX/user.reg"

if [[ ${1:-} == --uninstall ]]; then
    rm -f "$GAME/dinput8.dll" "$GAME/reframework/autorun/pragmata_suppress_mouse_switch.lua"
    sed -i '/^"dinput8"="native,builtin"$/d' "$REG"
    echo "Removed. (REFramework's own files in $GAME/reframework were left alone.)"
    exit 0
fi

# The script hooks specific game functions; a patch can move or rename them.
if ! build_check "$LIB"; then
    [[ ${1:-} == --force ]] || { echo "Refusing: rerun with --force to try anyway (check FINDINGS.md)." >&2; exit 1; }
    echo "--force: installing on an untested build." >&2
fi

if [[ ! -f $REF_ZIP ]]; then
    mkdir -p vendor
    curl -fsSL -o "$REF_ZIP" "https://github.com/praydog/REFramework-nightly/releases/download/$REF_TAG/REFramework.zip"
fi
echo "$REF_SHA  $REF_ZIP" | sha256sum -c --quiet

unzip -qo "$REF_ZIP" dinput8.dll -d "$GAME"
mkdir -p "$GAME/reframework/autorun"
install -m644 reframework/autorun/pragmata_suppress_mouse_switch.lua "$GAME/reframework/autorun/"

# REFramework's menu captures the mouse (and so the gyro) while open: start closed.
CFG="$GAME/re2_fw_config.txt"
touch "$CFG"
for kv in REFrameworkConfig_MenuOpen=false REFrameworkConfig_RememberMenuState=true; do
    k=${kv%%=*}
    if grep -q "^$k=" "$CFG"; then sed -i "s/^$k=.*/$kv/" "$CFG"; else echo "$kv" >> "$CFG"; fi
done

# Load dinput8.dll from the game folder without a launch option.
if ! grep -q '^"dinput8"=' "$REG"; then
    cp "$REG" "$REG.bak-game-mods"
    python3 - "$REG" <<'PY'
import sys
p = sys.argv[1]
lines = open(p, newline='').read().split('\n')
i = next(n for n, l in enumerate(lines) if l.startswith('[Software\\\\Wine\\\\DllOverrides]'))
j = i + 1
while j < len(lines) and lines[j].startswith('#'):
    j += 1
lines.insert(j, '"dinput8"="native,builtin"')
open(p, 'w', newline='').write('\n'.join(lines))
PY
fi

echo "Installed into $GAME"
echo "Steam Input: use the Gamepad template with Gyro -> Mouse."
