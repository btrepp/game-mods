# The mod folder as a package, with the uevr-loader DLL and MechWarriorVR's UEVR plugins (built
# from source) in it.
{ runCommand, callPackage, uevr-loader }:
let
  mwvr-plugins = callPackage ./plugins { };
in
runCommand "mw5-mercs-vr" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm -r $out/default.nix $out/plugins
  cp -r ${mwvr-plugins}/plugins $out/profile/plugins
  cp ${uevr-loader}/version.dll $out/
''
