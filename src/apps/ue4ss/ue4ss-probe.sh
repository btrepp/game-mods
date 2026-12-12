#!/usr/bin/env bash
# Dev tool: install UE4SS (+ optional discovery probe) into MechWarrior 5: Clans.
#   tools/ue4ss/ue4ss-probe.sh            install UE4SS only
#   tools/ue4ss/ue4ss-probe.sh --probe    + one-shot class dump (see FINDINGS.md)
#   tools/ue4ss/ue4ss-probe.sh --uninstall
set -euo pipefail
cd "$(dirname "$0")"

UE4SS_VER=v4.0.0
UE4SS_ZIP=vendor/UE4SS_${UE4SS_VER}.zip
UE4SS_SHA=251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45

# Search every Steam library (Steam Machine may have it on another drive/SD card).
if [[ -z ${GAME:-} ]]; then
    while read -r lib; do
        [[ -d "$lib/steamapps/common/MechWarrior 5 Clans" ]] && GAME="$lib/steamapps/common/MechWarrior 5 Clans" && break
    done < <(sed -n 's/^\s*"path"\s*"\(.*\)"/\1/p' "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf")
fi
EXE=$(find "${GAME:-/nonexistent}" -path '*/Binaries/Win64/*-Win64-Shipping.exe' -print -quit 2>/dev/null || true)
[[ -n $EXE ]] || { echo "MechWarrior 5 Clans not found in any Steam library (set GAME=...)" >&2; exit 1; }
BIN=$(dirname "$EXE")
echo "game binaries: $BIN"

if [[ ${1:-} == --uninstall ]]; then
    rm -rf "$BIN/ue4ss" "$BIN/dwmapi.dll"
    echo "removed UE4SS"; exit 0
fi

if [[ ! -f $UE4SS_ZIP ]]; then
    mkdir -p vendor
    curl -fsSL -o "$UE4SS_ZIP" \
        "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/$UE4SS_VER/UE4SS_$UE4SS_VER.zip"
fi
echo "$UE4SS_SHA  $UE4SS_ZIP" | sha256sum -c --quiet

unzip -qo "$UE4SS_ZIP" -d "$BIN"
mods=""
if [[ ${1:-} == --probe ]]; then
    cp -r Probe "$BIN/ue4ss/Mods/"
    mods="Probe : 1"
fi
# Only the probe + UE4SS's built-in keybinds; the bundled example mods stay off.
printf '%s\n\nKeybinds : 1\n' "$mods" > "$BIN/ue4ss/Mods/mods.txt"

echo
echo "Installed. In Steam > MechWarrior 5: Clans > Properties > Launch Options, set:"
echo '    WINEDLLOVERRIDES="dwmapi=n,b" %command%'
echo "Log: $BIN/ue4ss/UE4SS.log"
