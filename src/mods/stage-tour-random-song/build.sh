#!/usr/bin/env bash
# Compile RandomSong.dll against an installed BepInEx and the interop files it generated.
#   ./build.sh GAME_DIR [OUT_DIR]
# Those come from the game, so they can't be shipped or built in CI. Needs nix, or
# DOTNET_ROOT_SDK pointing at a .NET 8 SDK.
set -euo pipefail
SRC=$(cd "$(dirname "$0")" && pwd)
GAME=${1:?usage: build.sh GAME_DIR [OUT_DIR]} OUT=${2:-$SRC}
SDK=${DOTNET_ROOT_SDK:-$(nix build --no-link --print-out-paths nixpkgs#dotnet-sdk_8)}
DOTNET=$(find -L "$SDK" -name dotnet -type f -perm -u+x | head -1)
CSC=$(find -L "$SDK" -path '*Roslyn/bincore/csc.dll' | head -1)
rsp=$(mktemp); trap 'rm -f "$rsp"' EXIT
{
    echo "-nologo -noconfig -nostdlib -target:library -langversion:latest -unsafe -optimize -deterministic"
    echo "-out:\"$OUT/RandomSong.dll\""
    for dll in "$GAME"/dotnet/*.dll "$GAME"/BepInEx/core/*.dll "$GAME"/BepInEx/interop/*.dll; do
        case ${dll##*/} in
        # native libraries, not .NET ones
        clr*.dll | coreclr.dll | mscordac*.dll | mscordbi.dll | hostpolicy.dll | dobby.dll) ;;
        *) echo "-r:\"$dll\"" ;;
        esac
    done
    echo "\"$SRC/RandomSong.cs\""
} > "$rsp"
"$DOTNET" "$CSC" "@$rsp"
echo "Built $OUT/RandomSong.dll"
