#!/usr/bin/env bash
# Keep MechWarrior 5: Clans in gamepad mode so Steam Input gyro-to-mouse doesn't
# flip it to keyboard/mouse (see FINDINGS.md). Sets one CVar in the user Engine.ini.
#   ./install.sh              set MW.ShowAsConsole=1
#   ./install.sh 0            back to normal PC behaviour
set -euo pipefail
cd "$(dirname "$0")"

APPID=2000890
VALUE=${1:-1}

# Is this the game build in modset.toml? 0 = yes, 2 = no.
build_check() {
    local tested build
    tested=$(sed -n 's/^target = .*tested-build = \([0-9]*\).*/\1/p' modset.toml)
    build=$(sed -n 's/.*"buildid"\s*"\([0-9]*\)".*/\1/p' "$1/steamapps/appmanifest_$APPID.acf")
    [[ -n $build && $build == "$tested" ]] && return 0
    echo "The game is build ${build:-unknown}; this mod was tested on $tested." >&2
    return 2
}

# Proton keeps the prefix in the library the game is installed in
# (Steam Machine may use another drive/SD card), so check every library.
PFX="" LIB=""
while read -r lib; do
    [[ -d "$lib/steamapps/compatdata/$APPID/pfx" ]] && PFX="$lib/steamapps/compatdata/$APPID/pfx" && LIB=$lib && break
done < <(sed -n 's/^\s*"path"\s*"\(.*\)"/\1/p' "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf")
[[ -n $PFX ]] || { echo "No Proton prefix for MW5: Clans yet - launch the game once, then rerun." >&2; exit 1; }

# A config setting rarely breaks across patches: warn, don't stop.
build_check "$LIB" || echo "(continuing - it's only an ini setting)" >&2

INI="$PFX/drive_c/users/steamuser/AppData/Local/MW5Clans/Saved/Config/Windows/Engine.ini"
mkdir -p "$(dirname "$INI")"
touch "$INI"

# Set the key inside [SystemSettings], replacing any old value; leave the rest alone.
# The game writes CRLF, so match with \r stripped and emit lines in the file's style.
awk -v kv="MW.ShowAsConsole=$VALUE" '
    NR == 1 { eol = /\r$/ ? "\r" : "" }
    { line = $0; sub(/\r$/, "", line) }
    line ~ /^\[/ { if (insec && !done) { print kv eol; done = 1 } insec = (line == "[SystemSettings]") }
    insec && line ~ /^MW\.ShowAsConsole=/ { if (!done) { print kv eol; done = 1 } next }
    { print }
    END { if (!done) { if (!insec) print eol "\n[SystemSettings]" eol; print kv eol } }
' "$INI" > "$INI.tmp" && mv "$INI.tmp" "$INI"

echo "Set MW.ShowAsConsole=$VALUE in:"
echo "  $INI"
