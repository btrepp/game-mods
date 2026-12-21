# tdb_dump.dll: REFramework plugin that dumps an RE Engine game's type database.
{ stdenvNoCC, zig }:
stdenvNoCC.mkDerivation {
  pname = "tdb-dump";
  version = "1";
  src = ./.;
  nativeBuildInputs = [ zig ];
  buildPhase = ''
    export ZIG_GLOBAL_CACHE_DIR=$TMPDIR/zig
    zig cc -target x86_64-windows-gnu -O2 -s -shared -o tdb_dump.dll tdb_dump.c
  '';
  installPhase = "install -Dm644 tdb_dump.dll $out/tdb_dump.dll";
}
