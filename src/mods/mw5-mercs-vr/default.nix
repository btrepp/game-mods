# The mod folder as a package: the uevr-loader DLL and MechWarriorVR's UEVR plugins
# (built from source) in, and in vendor/ the pinned UEVR nightly, UE4SS release and
# repak, so install.sh only needs the MechWarriorVR zip from Nexus.
{ runCommand, callPackage, fetchurl, repak, uevr-loader }:
let
  uevr = fetchurl {
    url = "https://github.com/praydog/UEVR-nightly/releases/download/nightly-01143-4ee5c6b6162dee2291fc75f9dfc57667f6d45a2d/uevr.zip";
    sha256 = "4cd6932d1d01168178aef70499d40b101ea6f19868cf76099d8e0087ef8dc6d8";
  };
  ue4ss = fetchurl {
    url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip";
    sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45";
  };
  mwvr-plugins = callPackage ./plugins { };
in
runCommand "mw5-mercs-vr" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm -r $out/default.nix $out/plugins
  cp -r ${mwvr-plugins}/plugins $out/profile/plugins
  cp ${uevr-loader}/version.dll $out/
  mkdir -p $out/vendor
  ln -s ${uevr} $out/vendor/uevr-nightly-01143-4ee5c6b6162dee2291fc75f9dfc57667f6d45a2d.zip
  ln -s ${ue4ss} $out/vendor/UE4SS_v4.0.0.zip
  ln -s ${repak}/bin/repak $out/vendor/repak
''
