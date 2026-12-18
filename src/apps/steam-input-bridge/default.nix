# The bridge DLL (xinput1_4.dll), cross-compiled for Windows x64 with zig.
{ runCommand, zig }:
runCommand "steam-input-bridge" { nativeBuildInputs = [ zig ]; } ''
  export XDG_CACHE_HOME=$TMPDIR
  mkdir -p $out
  zig cc -target x86_64-windows-gnu -O2 -Wall -Wextra -shared \
    -I${./.} -o $out/xinput1_4.dll ${./bridge.c} ${./unreal.c} ${./xinput1_4.def}
''
