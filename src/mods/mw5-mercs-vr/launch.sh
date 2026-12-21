#!/bin/sh
# Steam launch wrapper for MW5 Mercenaries: VR when a WiVRn headset is connected, else flat.
# Steam launch options:  ~/.local/share/mw5-mercs-vr/launch.sh %command% -nohmd
# WiVRn sets the active OpenXR runtime only while a headset is connected.
log="${XDG_STATE_HOME:-$HOME/.local/state}/mw5-mercs-vr.log"
mkdir -p "$(dirname "$log")"
if [ -f "${XDG_CONFIG_HOME:-$HOME/.config}/openxr/1/active_runtime.json" ]; then
    echo "$(date '+%F %T') VR: headset connected" >> "$log"
    export PRESSURE_VESSEL_IMPORT_OPENXR_1_RUNTIMES=1
    export PRESSURE_VESSEL_FILESYSTEMS_RW=/var/lib/flatpak/app/io.github.wivrn.wivrn
else
    echo "$(date '+%F %T') flat: no headset connected" >> "$log"
    # No OpenVR runtime for Proton to probe, and no UEVR.
    export VR_PATHREG_OVERRIDE=/nonexistent/openvrpaths.vrpath
    export UEVR_LOADER_DISABLE=1
fi
exec "$@"
