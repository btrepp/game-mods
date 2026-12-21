#!/usr/bin/env bash
# Install VR for MechWarrior 5: Mercenaries on Linux / SteamOS (Proton), played with a
# WiVRn headset: MechWarriorVR 2.60 (patched for game 1.16), UEVR, and HUD readability.
#   ./install.sh             install (finds the two Nexus downloads in ~/Downloads)
#   ./install.sh --mwvr ZIP --profile ZIP   use these Nexus downloads instead
#   ./install.sh --uninstall remove it all again
#   ./install.sh --force     install even if the game build is outside mod.json's tested range
# Run with the game closed. Then set the game's Steam launch options to
#   ~/.local/share/mw5-mercs-vr/launch.sh %command% -nohmd
APPID=784080
GAMEDIR="MechWarrior 5 Mercenaries"
EXEDIR="MW5Mercs/Binaries/Win64"
PROCESS='MechWarrior-Win64-Shipping[.]exe'
# Nexus mod 1009 (MechWarriorVR), files you download yourself: the mod and its UEVR profile.
MWVR_SHA=c033f2dadf96c96c6b451a0a90a69620f7e78eca30201adc3f01a8793c3e980f      # MechWarriorVR 2.60
PROFILE_SHA=ee58b749e9b64af2c012ca18f5e1f342c8ad51eaecb616e9165c7833ca7c7c74   # UEVR Plugins 2.52
UEVR_TAG=nightly-01143-4ee5c6b6162dee2291fc75f9dfc57667f6d45a2d
UEVR_SHA=4cd6932d1d01168178aef70499d40b101ea6f19868cf76099d8e0087ef8dc6d8
UEVR_ZIP=vendor/uevr-$UEVR_TAG.zip
UE4SS_VER=v4.0.0
UE4SS_SHA=251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45
UE4SS_ZIP=vendor/UE4SS_$UE4SS_VER.zip
REPAK_VER=v0.2.3
REPAK_SHA=933bdb8e26f34e8fd70ea50201efca39df041de58aa83b1cd6eb83da124a2046
# UE4SS hooks that crash MW5 Clans ~16 s after start; off for Mercs too (same as
# mw5-mercs-steam-input). HudContrast needs none.
UE4SS_OFF=(InitGameState LoadMap CallFunctionByNameWithArguments BeginPlay EndPlay LocalPlayerExec AActorTick GameViewportClientTick ProcessConsoleExec UStructLink)
# UEVR profile settings this setup was tested with (see README).
PROFILE_SET=(
    Frontend_RequestedRuntime=openvr_api.dll   # WiVRn's xrizer (OpenVR) under Proton
    VR_ControllersAllowed=false                # gamepad play: no motion controllers
    FrameworkConfig_RememberMenuState=true     # keep the UEVR menu closed at start
    FrameworkConfig_MenuOpen=false
)
SHARE="${XDG_DATA_HOME:-$HOME/.local/share}"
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

# fetch FILE URL SHA: download into vendor/ unless present, then verify.
fetch() {
    if [[ ! -f $1 ]]; then
        mkdir -p vendor
        curl -fsSL -o "$1.part" "$2" && mv "$1.part" "$1"
    fi
    echo "$3  $1" | sha256sum -c --quiet
}

# find_download SHA [ZIP]: the given zip, or the zip in ~/Downloads with this sha256.
find_download() {
    if [[ -n ${2:-} ]]; then
        echo "$1  $2" | sha256sum -c --quiet >&2 || { echo "$2 is not the expected file." >&2; return 1; }
        echo "$2"; return
    fi
    local z
    for z in "$HOME"/Downloads/*.zip; do
        [[ -f $z ]] && [[ $(sha256sum "$z" | cut -d' ' -f1) == "$1" ]] && { echo "$z"; return; }
    done
    return 1
}

# set_override DLL: load DLL from the game folder (Wine DllOverrides), without launch options.
set_override() {
    grep -q "^\"$1\"=" "$REG" && return
    [[ -f $REG.bak-game-mods ]] || cp "$REG" "$REG.bak-game-mods"
    python3 - "$REG" "$1" <<'PY'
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
}

# modlist_enable NAME 0|1: (un)list the mod in the game's own mod manager list.
modlist_enable() {
    python3 - "$MODS_DIR/modlist.json" "$1" "$2" <<'PY'
import json, os, sys
path, name, on = sys.argv[1], sys.argv[2], sys.argv[3] == "1"
d = json.load(open(path)) if os.path.exists(path) else {"modStatus": {}}
st = d.setdefault("modStatus", {})
if on:
    st.setdefault(name, {})["bEnabled"] = True
else:
    st.pop(name, None)
json.dump(d, open(path, "w"), indent="\t")
PY
}

MWVR_ARG="" PROFILE_ARG="" MODE=install FORCE=0
while [[ $# -gt 0 ]]; do
    case $1 in
        --mwvr) MWVR_ARG=$2; shift 2 ;;
        --profile) PROFILE_ARG=$2; shift 2 ;;
        --uninstall) MODE=uninstall; shift ;;
        --force) FORCE=1; shift ;;
        *) echo "Unknown option $1" >&2; exit 1 ;;
    esac
done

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
BIN="${GAME:?}/${EXEDIR:?}"
MODS_DIR="$GAME/MW5Mercs/Mods"
MWVR_DIR="$MODS_DIR/MechWarriorVR"
THIRD="$GAME/Engine/Binaries/ThirdParty"
USERDIR="$PFX/drive_c/users/steamuser/AppData"
PROFILE="$USERDIR/Roaming/UnrealVRMod/MechWarrior-Win64-Shipping"
GAME_INI="$USERDIR/Local/MW5Mercs/Saved/Config/WindowsNoEditor/Game.ini"
MARK=.installed-by-game-mods
UE4SS_MARK="$BIN/ue4ss/$MARK"
UE4SS_MODS="$BIN/ue4ss/Mods/mods.txt"

if [[ $MODE == uninstall ]]; then
    rm -f "${BIN:?}/version.dll" "${BIN:?}/uevr_loader.log"
    rm -rf "${BIN:?}/uevr"
    sed -i '/^"version"="native,builtin"\r\?$/d' "$REG"
    [[ -f $MWVR_DIR/$MARK ]] && rm -rf "${MWVR_DIR:?}" && modlist_enable MechWarriorVR 0
    if [[ -f $PROFILE/$MARK ]]; then
        rm -rf "${PROFILE:?}"
        [[ -d $PROFILE.bak-game-mods ]] && mv "$PROFILE.bak-game-mods" "$PROFILE"
    fi
    for d in Oculus OpenVR; do
        [[ -d $THIRD/$d.off-for-uevr && ! -e $THIRD/$d ]] && mv "$THIRD/$d.off-for-uevr" "$THIRD/$d"
    done
    rm -rf "${BIN:?}/ue4ss/Mods/HudContrast"
    [[ -f $UE4SS_MODS ]] && sed -i '/^HudContrast : /d' "$UE4SS_MODS"
    # UE4SS goes only if we installed it and no other mod still uses it.
    if [[ -f $UE4SS_MARK ]] && ! grep -q ' : 1' "$UE4SS_MODS" 2>/dev/null; then
        rm -rf "${BIN:?}/ue4ss" "${BIN:?}/dwmapi.dll"
        sed -i '/^"dwmapi"="native,builtin"\r\?$/d' "$REG"
    fi
    rm -f "$SHARE/mw5-mercs-vr/launch.sh" "$SHARE/applications/mw5-mercs-vr.desktop"
    rmdir "$SHARE/mw5-mercs-vr" 2>/dev/null || true
    echo "Removed. Set the game's Steam launch options back to empty (or just %command%)."
    echo "Game.ini keeps enableHeadAim=False; MechWarriorVR's own setting, harmless without it."
    exit 0
fi

[[ -f version.dll ]] || { echo "version.dll missing: use a release zip or 'nix build .#<mod>'." >&2; exit 1; }
if ! build_check "$LIB"; then
    [[ $FORCE == 1 ]] || { echo "Refusing: rerun with --force to try anyway." >&2; exit 1; }
    echo "--force: installing on an untested build." >&2
fi

MWVR_ZIP=$(find_download "$MWVR_SHA" "$MWVR_ARG") || {
    echo "MechWarriorVR 2.60 not found. Download it from https://www.nexusmods.com/mechwarrior5mercenaries/mods/1009" >&2
    echo "(main file 'MechWarriorVR', version 2.60) into ~/Downloads, or pass --mwvr ZIP." >&2
    exit 1; }
PROFILE_ZIP=$(find_download "$PROFILE_SHA" "$PROFILE_ARG") || {
    echo "MechWarriorVR's UEVR profile not found. Download 'UEVR Plugins (REQUIRED FOR BOTH VR AND" >&2
    echo "FLATSCREEN)' 2.52 from the same Nexus page into ~/Downloads, or pass --profile ZIP." >&2
    exit 1; }
if [[ -e $BIN/version.dll ]] && ! grep -q uevr-loader "$BIN/version.dll"; then
    echo "$BIN/version.dll exists and isn't ours; not overwriting." >&2; exit 1
fi
if [[ -d $MWVR_DIR && ! -f $MWVR_DIR/$MARK ]]; then
    echo "$MWVR_DIR exists (installed by hand?). Remove it first; this installs a patched copy." >&2; exit 1
fi

# repak: ours (nix), one on PATH, or the pinned release.
REPAK=vendor/repak
if [[ ! -x $REPAK ]]; then
    if command -v repak >/dev/null; then REPAK=$(command -v repak)
    else
        fetch "vendor/repak-$REPAK_VER.tar.xz" \
            "https://github.com/trumank/repak/releases/download/$REPAK_VER/repak_cli-x86_64-unknown-linux-gnu.tar.xz" "$REPAK_SHA"
        tar -xJf "vendor/repak-$REPAK_VER.tar.xz" -C vendor --strip-components=1 repak_cli-x86_64-unknown-linux-gnu/repak
    fi
fi
fetch "$UEVR_ZIP" "https://github.com/praydog/UEVR-nightly/releases/download/$UEVR_TAG/uevr.zip" "$UEVR_SHA"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# MechWarriorVR: patched paks + its mod.json and Resources, enabled in the game's mod list.
echo "Patching MechWarriorVR's paks (copies ~900 MB)..."
unzip -q "$MWVR_ZIP" -d "$TMP/mwvr"
./patch-paks.sh "$REPAK" "$TMP/mwvr/MechWarriorVR/Paks" "$TMP/paks"
rm -rf "${MWVR_DIR:?}"
mkdir -p "$MWVR_DIR"
cp -r "$TMP/mwvr/MechWarriorVR/mod.json" "$TMP/mwvr/MechWarriorVR/Resources" "$MWVR_DIR/"
mv "$TMP/paks" "$MWVR_DIR/Paks"
touch "$MWVR_DIR/$MARK"
modlist_enable MechWarriorVR 1

# UEVR: the loader (version.dll) loads it from uevr/ once the main menu is up.
install -m644 version.dll "$BIN/version.dll"
mkdir -p "$BIN/uevr"
unzip -qo "$UEVR_ZIP" UEVRBackend.dll UEVRPluginNullifier.dll openvr_api.dll LuaVR.dll -d "$BIN/uevr"
set_override version
# The engine's own VR plugins make UEVR ask for -nohmd; with them moved aside it attaches clean.
for d in Oculus OpenVR; do
    [[ -d $THIRD/$d ]] && mv "$THIRD/$d" "$THIRD/$d.off-for-uevr"
done

# MechWarriorVR's UEVR profile (its plugins draw the cockpit HUD and cameras).
if [[ -d $PROFILE && ! -f $PROFILE/$MARK ]]; then
    [[ -d $PROFILE.bak-game-mods ]] || mv "$PROFILE" "$PROFILE.bak-game-mods"
fi
rm -rf "${PROFILE:?}"
mkdir -p "$PROFILE"
unzip -q "$PROFILE_ZIP" -d "$TMP/profile"
unzip -q "$TMP/profile/MechWarrior-Win64-Shipping.zip" -d "$PROFILE"
for kv in "${PROFILE_SET[@]}"; do
    k=${kv%%=*}
    if grep -q "^$k=" "$PROFILE/config.txt"; then sed -i "s|^$k=.*|$kv|" "$PROFILE/config.txt"
    else printf '%s\n' "$kv" >> "$PROFILE/config.txt"; fi
done
touch "$PROFILE/$MARK"

# Head is look-only; gyro/stick aim (MechWarriorVR's head aim off).
mkdir -p "$(dirname "$GAME_INI")"
touch "$GAME_INI"
python3 - "$GAME_INI" <<'PY'
import re, sys
p = sys.argv[1]
s = open(p, newline='').read()
nl = '\r\n' if '\r\n' in s else '\n'
if re.search(r'^\[MechWarriorVR\]', s, re.M):
    if re.search(r'^enableHeadAim=', s, re.M):
        s = re.sub(r'^enableHeadAim=.*$', 'enableHeadAim=False', s, flags=re.M)
    else:
        s = re.sub(r'^(\[MechWarriorVR\][^\n]*\n)', r'\1enableHeadAim=False' + nl, s, count=1, flags=re.M)
else:
    s = s.rstrip('\r\n') + (nl if s else '') + '[MechWarriorVR]' + nl + 'enableHeadAim=False' + nl
open(p, 'w', newline='').write(s)
PY

# UE4SS runs HudContrast (readable HUD). Keep a UE4SS the player installed themselves.
if [[ -e $BIN/ue4ss/UE4SS.dll && ! -f $UE4SS_MARK ]]; then
    echo "UE4SS is already installed: leaving it. If the game crashes, turn these off in" >&2
    echo "  ue4ss/UE4SS-settings.ini [Hooks]: $(printf "Hook%s " "${UE4SS_OFF[@]}")" >&2
elif [[ ! -e $BIN/ue4ss/UE4SS.dll ]]; then
    fetch "$UE4SS_ZIP" "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/$UE4SS_VER/UE4SS_$UE4SS_VER.zip" "$UE4SS_SHA"
    unzip -qo "$UE4SS_ZIP" dwmapi.dll ue4ss/UE4SS.dll ue4ss/LICENSE ue4ss/UE4SS-settings.ini -d "$BIN"
    touch "$UE4SS_MARK"
    for h in "${UE4SS_OFF[@]}"; do
        sed -i -E "s/^(Hook$h\s*=\s*)1/\10/" "$BIN/ue4ss/UE4SS-settings.ini"
    done
fi
mkdir -p "$BIN/ue4ss/Mods"
rm -rf "${BIN:?}/ue4ss/Mods/HudContrast"
cp -r --no-preserve=mode ue4ss/HudContrast "$BIN/ue4ss/Mods/"
touch "$UE4SS_MODS"
grep -q '^HudContrast : ' "$UE4SS_MODS" || printf 'HudContrast : 1\n' >> "$UE4SS_MODS"
set_override dwmapi

# Launch wrapper (VR when a WiVRn headset is connected, else flat) and the WiVRn app entry.
install -Dm755 launch.sh "$SHARE/mw5-mercs-vr/launch.sh"
install -Dm644 mw5-mercs-vr.desktop "$SHARE/applications/mw5-mercs-vr.desktop"

echo "Installed into $GAME"
echo "Now set the game's Steam launch options to:"
echo "  $SHARE/mw5-mercs-vr/launch.sh %command% -nohmd"
