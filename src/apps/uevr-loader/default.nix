# uevr-loader: version.dll that loads UEVR from <exe dir>/uevr once engine startup is done.
# Cross-compiled for Windows x64 with zig.
{ runCommand, zig }:
runCommand "uevr-loader" { nativeBuildInputs = [ zig ]; } ''
  export XDG_CACHE_HOME=$TMPDIR
  mkdir -p $out
  zig cc -target x86_64-windows-gnu -O2 -Wall -Wextra -shared -o $out/version.dll ${./loader.c} ${./version.def}
  rm -f $out/*.pdb $out/*.lib
''
