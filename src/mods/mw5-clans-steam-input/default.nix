# The mod folder as a package, with the steam-input-bridge DLL built in and the pinned
# UE4SS release in vendor/ so install.sh runs offline.
{ runCommand, fetchurl, steam-input-bridge }:
let
  ue4ss = fetchurl {
    url = "https://github.com/UE4SS-RE/RE-UE4SS/releases/download/v4.0.0/UE4SS_v4.0.0.zip";
    sha256 = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45";
  };
in
runCommand "mw5-clans-steam-input" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
  cp ${steam-input-bridge}/xinput1_4.dll $out/
  mkdir -p $out/vendor
  ln -s ${ue4ss} $out/vendor/UE4SS_v4.0.0.zip
''
