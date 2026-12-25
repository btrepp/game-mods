# uevr-loader: version.dll that loads UEVR from <exe dir>/uevr once engine startup is done.
# Cross-compiled for Windows x64 with zig.
# -s: no debug info. Its CodeView record holds the build directory, which varies
# between builders, and the PE timestamp hashes it: unstripped builds differ by machine.
{ runCommand, zig }:
runCommand "uevr-loader" { nativeBuildInputs = [ zig ]; } ''
  export XDG_CACHE_HOME=$TMPDIR
  mkdir -p $out
  zig cc -target x86_64-windows-gnu -O2 -s -Wall -Wextra -shared -o $out/version.dll ${./loader.c} ${./version.def}
  rm -f $out/*.pdb $out/*.lib
  cp ${./modset.toml} $out/modset.toml
  cp ${./modset.lock} $out/modset.lock
  cp ${./README.md} $out/README.md
''
