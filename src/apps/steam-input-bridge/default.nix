# The bridge DLL, cross-compiled for Windows x64 with zig, under both XInput names games
# import: xinput1_4.dll (newer Unreal games) and xinput1_3.dll (Unreal 4 games like MW5
# Mercenaries). Same code and exports; only the library name differs.
# -s: no debug info. Its CodeView record holds the build directory, which varies
# between builders, and the PE timestamp hashes it: unstripped builds differ by machine.
{ runCommand, zig }:
runCommand "steam-input-bridge" { nativeBuildInputs = [ zig ]; } ''
  export XDG_CACHE_HOME=$TMPDIR
  mkdir -p $out
  for v in 1_4 1_3; do
    sed "s/xinput1_4/xinput$v/" ${./xinput1_4.def} > xinput$v.def
    zig cc -target x86_64-windows-gnu -O2 -s -Wall -Wextra -shared \
      -I${./.} -o $out/xinput$v.dll ${./bridge.c} ${./unreal.c} xinput$v.def
  done
  rm -f $out/*.pdb $out/*.lib
''
