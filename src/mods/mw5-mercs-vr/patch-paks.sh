#!/usr/bin/env bash
# patch-paks.sh REPAK SRC_PAKS_DIR OUT_DIR
# Repack MechWarriorVR 2.60's paks so they work on MW5 Mercenaries 1.16 (see FINDINGS.md):
#   MechWarriorVR.pak, BATTLETECH_3015_Interfaces.pak  drop the root MW5Mercs/AssetRegistry.bin
#       (it replaces the game's registry: base start conditions vanish, new games don't start)
#   MechWarriorVR_Overrides.pak  drop InstantActionSceneManager (crashes Instant Action on 1.16)
# Each pak keeps its version, mount point and path-hash seed. Other paks are copied as-is.
# repak's output isn't byte-reproducible (entry order varies), so the check is the file list.
set -euo pipefail
REPAK=$1 SRC=$2 OUT=$3
declare -A DROP=(
    [MechWarriorVR]="MW5Mercs/AssetRegistry.bin"
    [BATTLETECH_3015_Interfaces]="MW5Mercs/AssetRegistry.bin"
    [MechWarriorVR_Overrides]="MW5Mercs/Content/UI/FrontEnd/InstantAction/InstantActionSceneManager.uasset MW5Mercs/Content/UI/FrontEnd/InstantAction/InstantActionSceneManager.uexp"
)
mkdir -p "$OUT"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

for pak in "$SRC"/*.pak; do
    name=$(basename "$pak" .pak)
    if [[ -z ${DROP[$name]:-} ]]; then
        cp "$pak" "$OUT/"
        continue
    fi
    info=$("$REPAK" info "$pak")
    mount=$(sed -n 's/^mount point: //p' <<<"$info")
    version=$(sed -n 's/^version: //p' <<<"$info")
    seed=$(sed -n 's/^path hash seed: Some(\(.*\))$/\1/p' <<<"$info")
    [[ $mount == ../../../MW5Mercs/ && -n $version && -n $seed ]] ||
        { echo "$name.pak: unexpected layout:"$'\n'"$info" >&2; exit 1; }
    "$REPAK" unpack -q -o "$WORK/$name" "$pak"
    for f in ${DROP[$name]}; do
        [[ -f $WORK/$name/$f ]] || { echo "$name.pak has no $f (already patched?)" >&2; exit 1; }
        rm "$WORK/$name/$f"
    done
    # Pack from MW5Mercs/: repak prefixes the mount point, packing the root doubles the paths.
    "$REPAK" pack -q --version "$version" -m "$mount" -p $((16#$seed)) "$WORK/$name/MW5Mercs" "$OUT/$name.pak"
    # Exactly the dropped files are gone.
    diff <("$REPAK" list "$pak" | grep -vxF -f <(tr ' ' '\n' <<<"${DROP[$name]}") | sort) \
         <("$REPAK" list "$OUT/$name.pak" | sort) >/dev/null ||
        { echo "$name.pak: repacked file list differs" >&2; exit 1; }
    echo "patched $name.pak"
done
