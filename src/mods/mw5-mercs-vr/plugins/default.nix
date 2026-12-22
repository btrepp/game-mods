# MechWarriorVR's UEVR plugins (HUD, HeadAim, Cameras, MechShakerBridge), built from
# sicsix's MIT source (github.com/sicsix/MW5-UEVR-Plugins) instead of the Nexus zip.
# Upstream builds with MSVC; clang.patch fixes the 4 spots clang rejects. game-1.16.patch
# adds 1.16 signatures for the HUD and Cameras plugins' engine hooks (tried after the 1.12
# ones).
# Cross-compiled with zig like uevr-loader; -s for the same reproducibility reason.
{ runCommand, fetchFromGitHub, zig }:
let
  src = fetchFromGitHub {
    owner = "sicsix";
    repo = "MW5-UEVR-Plugins";
    rev = "2214b0efb862c121c79109be5ea4bb731934ac37";
    hash = "sha256-AQ8iNgmtbB00SJwFiqxAvKUfJGk/xMVrC2fgbXoSRbU=";
  };
  # the commit their ext/glm submodule pins
  glm = fetchFromGitHub {
    owner = "g-truc";
    repo = "glm";
    rev = "e7714885929f1dcd2bdc2531cc99d3c1dc6daa18";
    hash = "sha256-3OoAyAHnrm6fusOhBWhMGuO5SEonqAqOyMkiKyE4GBA=";
  };
  # not vendored upstream; v1.3.4
  minhook = fetchFromGitHub {
    owner = "TsudaKageyu";
    repo = "minhook";
    rev = "c3fcafdc10146beb5919319d0683e44e3c30d537";
    hash = "sha256-0eGFfg365bb4zic1WTHMvKHbxuhhGp72/clu8OklHXs=";
  };
in
runCommand "mwvr-plugins" { nativeBuildInputs = [ zig ]; } ''
  export XDG_CACHE_HOME=$TMPDIR
  cp -r ${src} s && chmod -R u+w s && cd s
  patch -p1 < ${./clang.patch}
  patch -p1 < ${./game-1.16.patch}

  # mingw ships xinput.h lowercase; the uevr header asks for Xinput.h
  mkdir shim lib
  echo '#include <xinput.h>' > shim/Xinput.h
  # HUD links d3dcompiler (#pragma comment(lib, "d3dcompiler.lib")); zig has no import lib
  printf 'LIBRARY d3dcompiler_47.dll\nEXPORTS\nD3DCompile\nD3DCompileFromFile\nD3DReflect\nD3DCreateBlob\n' > lib/d3dc.def
  zig dlltool -d lib/d3dc.def -l lib/libd3dcompiler.a -m i386:x86-64

  for c in buffer.c hook.c trampoline.c hde/hde64.c; do
    zig cc -target x86_64-windows-gnu -O2 -I${minhook}/include -c ${minhook}/src/$c -o lib/$(basename $c).o
  done

  mkdir -p $out/plugins/shaders
  build() {
    zig c++ -target x86_64-windows-gnu -std=c++23 -O2 -s -shared \
      -fms-extensions '-D_ReturnAddress()=__builtin_return_address(0)' \
      -Ishim -Iinclude -Iext/uevr/include -Iext/sig/include -I${glm} -I${minhook}/include -Isrc/$1 \
      src/$1/*.cpp lib/*.o -Llib -ld3d11 -lpsapi -o $out/plugins/$2.dll
  }
  build hud HUD
  build head_aim HeadAim
  build cameras Cameras
  build mechshaker_bridge MechShakerBridge
  cp src/hud/shaders/*.hlsl $out/plugins/shaders/
  cp LICENSE $out/plugins/LICENSE.MW5-UEVR-Plugins
  rm -f $out/plugins/*.pdb $out/plugins/*.lib
''
