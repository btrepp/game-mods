#!/usr/bin/env bash
# Install native Steam Input for MechWarrior 5: Mercenaries on Linux / SteamOS (Proton).
#   ./install.sh             install the bridge DLL + controller_config, set the xinput1_3 override,
#                            and UE4SS + the SteamInputState script (switches action sets by game mode)
#   ./install.sh --uninstall remove them again
#   ./install.sh --force     install even if the game build is outside mod.json's tested range
# Run with the game closed.
APPID=784080
GAMEDIR="MechWarrior 5 Mercenaries"
EXEDIR="MW5Mercs/Binaries/Win64"
PROCESS='MechWarrior-Win64-Shipping[.]exe'
UE4SS_VER=v4.0.0
UE4SS_SHA=251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45
UE4SS_ZIP=vendor/UE4SS_$UE4SS_VER.zip
# UE4SS hooks that crash MW5 Clans ~16 s after start; off here too (Mercs runs fine with
# them off, untested with them on). The script needs none.
UE4SS_OFF=(InitGameState LoadMap CallFunctionByNameWithArguments BeginPlay EndPlay LocalPlayerExec AActorTick GameViewportClientTick ProcessConsoleExec UStructLink)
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
DLL="${GAME:?}/${EXEDIR:?}/xinput1_3.dll"
CC="${GAME:?}/controller_config"
BIN="${GAME:?}/${EXEDIR:?}"
MARK="$BIN/ue4ss/.installed-by-game-mods"

if [[ ${1:-} == --uninstall ]]; then
    rm -f "${DLL:?}" "${GAME:?}/${EXEDIR:?}/steam_input_bridge.log"
    [[ -d $CC ]] && chmod -R u+w "$CC"
    rm -rf "${CC:?}"
    sed -i '/^"xinput1_3"="native,builtin"\r\?$/d' "$REG"
    rm -rf "${BIN:?}/ue4ss/Mods/SteamInputState"
    rm -f "${BIN:?}/steam_input_state.txt"
    [[ -f ${BIN:?}/ue4ss/Mods/mods.txt ]] && sed -i '/^SteamInputState : /d' "$BIN/ue4ss/Mods/mods.txt"
    # UE4SS goes only if we installed it and no other mod (e.g. mw5-mercs-vr) still uses it.
    if [[ -f $MARK ]] && ! grep -q ' : 1' "$BIN/ue4ss/Mods/mods.txt" 2>/dev/null; then
        rm -rf "${BIN:?}/ue4ss" "${BIN:?}/dwmapi.dll"
        sed -i '/^"dwmapi"="native,builtin"\r\?$/d' "$REG"
    fi
    echo "Removed."
    exit 0
fi

[[ -f xinput1_3.dll ]] || { echo "xinput1_3.dll missing: use a release zip or 'nix build .#<mod>'." >&2; exit 1; }

# The bridge replaces the game's XInput DLL; a patch can change how the game loads it.
if ! build_check "$LIB"; then
    [[ ${1:-} == --force ]] || { echo "Refusing: rerun with --force to try anyway." >&2; exit 1; }
    echo "--force: installing on an untested build." >&2
fi
if [[ -e $DLL ]] && ! grep -q steam-input-bridge "$DLL"; then
    echo "$DLL exists and isn't ours; not overwriting." >&2
    exit 1
fi

install -m644 xinput1_3.dll "$DLL"
[[ -d $CC ]] && chmod -R u+w "$CC"
rm -rf "${CC:?}"
cp -r --no-preserve=mode controller_config "$CC"

# UE4SS runs the SteamInputState script. Keep a UE4SS the player installed themselves.
if [[ -e $BIN/ue4ss/UE4SS.dll && ! -f $MARK ]]; then
    echo "UE4SS is already installed: leaving it. If the game crashes, turn these off in" >&2
    echo "  ue4ss/UE4SS-settings.ini [Hooks]: $(printf "Hook%s " "${UE4SS_OFF[@]}")" >&2
else
    if [[ ! -f $UE4SS_ZIP ]]; then
        mkdir -p vendor
        curl -fsSL -o "$UE4SS_ZIP" "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/$UE4SS_VER/UE4SS_$UE4SS_VER.zip"
    fi
    echo "$UE4SS_SHA  $UE4SS_ZIP" | sha256sum -c --quiet
    unzip -qo "$UE4SS_ZIP" dwmapi.dll ue4ss/UE4SS.dll ue4ss/LICENSE ue4ss/UE4SS-settings.ini -d "$BIN"
    touch "$MARK"
    for h in "${UE4SS_OFF[@]}"; do
        sed -i -E "s/^(Hook$h\s*=\s*)1/\10/" "$BIN/ue4ss/UE4SS-settings.ini"
    done
fi
mkdir -p "$BIN/ue4ss/Mods"
rm -rf "${BIN:?}/ue4ss/Mods/SteamInputState"
cp -r --no-preserve=mode ue4ss/Mods/SteamInputState "$BIN/ue4ss/Mods/"
MODS="$BIN/ue4ss/Mods/mods.txt"
touch "$MODS"
grep -q '^SteamInputState : ' "$MODS" || printf 'SteamInputState : 1\n' >> "$MODS"

# Load xinput1_3.dll (the bridge) and dwmapi.dll (UE4SS's loader) from the game folder
# without a launch option.
for dll in xinput1_3 dwmapi; do
    grep -q "^\"$dll\"=" "$REG" && continue
    [[ -f $REG.bak-game-mods ]] || cp "$REG" "$REG.bak-game-mods"
    python3 - "$REG" "$dll" <<'PY'
import sys
p, dll = sys.argv[1], sys.argv[2]
lines = open(p, newline='').read().split('\n')
i = next(n for n, l in enumerate(lines) if l.startswith('[Software\\\\Wine\\\\DllOverrides]'))
j = i + 1
while j < len(lines) and lines[j].startswith('#'):
    j += 1
lines.insert(j, f'"{dll}"="native,builtin"')
open(p, 'w', newline='').write('\n'.join(lines))
PY
done

echo "Installed into $GAME"
echo "Steam Input will now show this game's own actions and the mod's default layout."
